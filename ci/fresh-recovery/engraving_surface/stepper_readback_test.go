// Built only into the native SeedHammer GUI test executable via go -overlay.
package gui

import (
	"bufio"
	"encoding/binary"
	"image"
	"image/png"
	"io"
	"os"
	"testing"
	"testing/synctest"

	"seedhammer.com/sysw"
)

// TestFreshCardMotion drives the real load, selection, confirm and engraving
// screens. The simulated engraver receives the production driver's pin words.
func TestFreshCardMotion(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		device := newEngravedAwarePlatform()
		sink := newEngraver()
		sink.keepWordsIn(t)
		device.engraver = sink
		device.display = sh2DisplaySize
		device.sysw = sysw.FileReader{Path: os.Getenv("DRILL_REGION")}
		ctx := NewContext(device)
		w := &chainWalk{t: t, ctx: ctx, eng: sink, pl: device, secret: true,
			pay: chainPayload{Digest: os.Getenv("DRILL_PAYLOAD_DIGEST")}}
		w.frame, w.drawer, w.quit = runUITouch(ctx, func() {
			if !syswLoadFlow(ctx, &descriptorTheme, ctx.Platform.SyswReader(), true) {
				return
			}
			obj, ok := newInputFlow(ctx, &descriptorTheme)
			if ok {
				engraveObjectFlow(ctx, &descriptorTheme, obj)
			}
			w.returned = true
		})
		defer w.quit()
		w.ingest()
		w.until("Seed from where?")
		w.confirm()
		w.until("Confirm Codex32 Secret")
		w.confirm()
		w.until("Hold button to start")
		w.engraveOnePlate()
		words, _ := sink.engraved()
		rasterizeMotion(t, sink.engravedWordsFile(), words)
	})
}

// Decode motor-direction, step and needle pins, without consulting the source
// card, QR matrix, glyphs or planned spline. The plate is sampled at 16 px/mm.
func rasterizeMotion(t *testing.T, motion string, words int) {
	t.Helper()
	f, err := os.Open(motion)
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	info, err := f.Stat()
	if err != nil || words == 0 || info.Size() != int64(words)*4 {
		t.Fatal("incomplete motor capture")
	}
	const pixelsPerMM = 16
	size := SquarePlate.Dims(pixelsPerMM)
	img := image.NewGray(image.Rect(0, 0, size.X, size.Y))
	for i := range img.Pix {
		img.Pix[i] = 255
	}
	radius := (engraverParams.StrokeWidth*pixelsPerMM + engraverParams.Millimeter) / (2 * engraverParams.Millimeter)
	x, y, prevX, prevY := 0, 0, -1, -1
	input := bufio.NewReaderSize(f, 64*1024)
	var raw [4]byte
	for wordIndex := range words {
		if _, err := io.ReadFull(input, raw[:]); err != nil {
			t.Fatal("truncated stepper word")
		}
		word := binary.LittleEndian.Uint32(raw[:])
		for tick := 0; tick < 6; tick++ {
			pins := (word >> (5 * tick)) & 31
			if pins == 0 { // The PIO halts at an all-low tick.
				if wordIndex != words-1 || word>>(5*tick) != 0 {
					t.Fatal("stepper stream contains motion after halt")
				}
				break
			}
			if pins&16 != 0 {
				if pins&2 != 0 {
					x--
				} else {
					x++
				}
			}
			if pins&8 != 0 {
				if pins&1 != 0 {
					y--
				} else {
					y++
				}
			}
			if pins&4 == 0 {
				continue
			}
			px, py := x*pixelsPerMM/engraverParams.Millimeter, y*pixelsPerMM/engraverParams.Millimeter
			if px == prevX && py == prevY {
				continue
			}
			prevX, prevY = px, py
			if px-radius < 0 || py-radius < 0 || px+radius >= size.X || py+radius >= size.Y {
				t.Fatal("needle-down motion outside the plate")
			}
			for dy := -radius; dy <= radius; dy++ {
				for dx := -radius; dx <= radius; dx++ {
					if dx*dx+dy*dy <= radius*radius {
						img.Pix[(py+dy)*img.Stride+px+dx] = 0
					}
				}
			}
		}
	}
	if prevX < 0 {
		t.Fatal("no needle-down motion")
	}
	out, err := os.OpenFile(os.Getenv("DRILL_IMAGE"), os.O_WRONLY|os.O_CREATE|os.O_EXCL, 0600)
	if err != nil {
		t.Fatal(err)
	}
	if err := png.Encode(out, img); err != nil {
		t.Fatal(err)
	}
	if err := out.Close(); err != nil {
		t.Fatal(err)
	}
}
