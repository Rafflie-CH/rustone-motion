// MP4 export pipeline: MediaCodec (H.264/AVC) + MediaMuxer, no FFmpeg.
// Frames come from the Rust renderer as straight-alpha RGBA8 bytes.
package com.rusone.motion.engine

import android.media.Image
import android.media.MediaCodec
import android.media.MediaCodecInfo
import android.media.MediaFormat
import android.media.MediaMuxer
import java.io.File

object Mp4Exporter {
    private const val TIMEOUT_US = 10_000L

    /**
     * Encode [frameCount] RGBA frames into an H.264 MP4 file.
     *
     * @param frameAt returns straight-alpha RGBA8 bytes of size width*height*4 for a frame.
     * @param onProgress called with (framesDone, frameCount) after each frame is queued.
     * Throws [IllegalStateException] with the real reason when the encoder or muxer fails;
     * a partial output file is deleted on failure.
     */
    fun encode(
        outFile: File,
        width: Int,
        height: Int,
        fps: Float,
        frameCount: Int,
        bitrate: Int,
        frameAt: (Int) -> ByteArray,
        onProgress: (Int, Int) -> Unit = { _, _ -> },
    ) {
        require(width > 0 && height > 0) { "invalid video size ${width}x$height" }
        require(frameCount > 0) { "nothing to export" }
        require(fps > 0f && fps <= 240f) { "invalid fps $fps" }
        // H.264 4:2:0 requires even dimensions; pad by one pixel when needed.
        val encW = width + (width and 1)
        val encH = height + (height and 1)
        outFile.parentFile?.mkdirs()
        if (outFile.exists()) outFile.delete()

        val codec = MediaCodec.createEncoderByType(MediaFormat.MIMETYPE_VIDEO_AVC)
        var muxer: MediaMuxer? = null
        var codecStarted = false
        var muxerStarted = false
        try {
            val format = MediaFormat.createVideoFormat(MediaFormat.MIMETYPE_VIDEO_AVC, encW, encH)
            format.setInteger(
                MediaFormat.KEY_COLOR_FORMAT,
                MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420Flexible,
            )
            format.setInteger(MediaFormat.KEY_BIT_RATE, bitrate)
            format.setInteger(MediaFormat.KEY_FRAME_RATE, fps.toInt().coerceAtLeast(1))
            format.setInteger(MediaFormat.KEY_I_FRAME_INTERVAL, 1)
            codec.configure(format, null, null, MediaCodec.CONFIGURE_FLAG_ENCODE)
            codec.start()
            codecStarted = true

            val m = MediaMuxer(outFile.absolutePath, MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4)
            muxer = m
            val info = MediaCodec.BufferInfo()
            var trackIndex = -1
            var eosQueued = false
            var outputDone = false
            val ptsUs = 1_000_000.0 / fps
            val yuv = ByteArray(encW * encH * 3 / 2)

            fun drain() {
                while (true) {
                    val outIdx = codec.dequeueOutputBuffer(info, TIMEOUT_US)
                    if (outIdx == MediaCodec.INFO_TRY_AGAIN_LATER) {
                        if (!eosQueued) return
                        continue
                    }
                    if (outIdx == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED) {
                        check(!muxerStarted) { "encoder output format changed twice" }
                        trackIndex = m.addTrack(codec.outputFormat)
                        m.start()
                        muxerStarted = true
                        continue
                    }
                    if (outIdx < 0) continue
                    val buf = codec.getOutputBuffer(outIdx)
                        ?: throw IllegalStateException("encoder returned no output buffer (index $outIdx)")
                    if (info.flags and MediaCodec.BUFFER_FLAG_CODEC_CONFIG != 0) {
                        info.size = 0
                    }
                    if (info.size > 0) {
                        check(muxerStarted) { "encoder wrote data before the output format was known" }
                        buf.position(info.offset)
                        buf.limit(info.offset + info.size)
                        m.writeSampleData(trackIndex, buf, info)
                    }
                    val isEos = info.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM != 0
                    codec.releaseOutputBuffer(outIdx, false)
                    if (isEos) {
                        outputDone = true
                        return
                    }
                }
            }

            fun dequeueInput(): Int {
                var attempts = 0
                while (true) {
                    val idx = codec.dequeueInputBuffer(TIMEOUT_US)
                    if (idx >= 0) return idx
                    drain()
                    attempts++
                    check(attempts < 2000) { "encoder did not provide an input buffer" }
                }
            }

            for (i in 0 until frameCount) {
                val rgba = frameAt(i)
                val expected = width * height * 4
                check(rgba.size >= expected) { "frame $i has ${rgba.size} bytes, expected $expected" }
                rgbaToI420(rgba, width, height, encW, encH, yuv)
                val inIdx = dequeueInput()
                val image = codec.getInputImage(inIdx)
                    ?: throw IllegalStateException("encoder input Image is not available (color format not flexible?)")
                copyI420ToImage(yuv, encW, encH, image)
                codec.queueInputBuffer(inIdx, 0, yuv.size, (i * ptsUs).toLong(), 0)
                drain()
                onProgress(i + 1, frameCount)
            }

            val inIdx = dequeueInput()
            codec.queueInputBuffer(
                inIdx,
                0,
                0,
                (frameCount * ptsUs).toLong(),
                MediaCodec.BUFFER_FLAG_END_OF_STREAM,
            )
            eosQueued = true
            drain()
            check(outputDone) { "encoder did not finish the stream" }
        } catch (t: Throwable) {
            runCatching { codec.stop() }
            runCatching { codec.release() }
            runCatching { muxer?.release() }
            outFile.delete()
            throw t
        } finally {
            if (codecStarted) runCatching { codec.stop() }
            runCatching { codec.release() }
            if (muxer != null) {
                if (muxerStarted) runCatching { muxer.stop() }
                runCatching { muxer.release() }
            }
        }
    }

    private fun clampByte(v: Int): Byte = v.coerceIn(0, 255).toByte()

    /** Straight-alpha RGBA8 -> planar I420 (BT.601 limited range), nearest-neighbour resize. */
    private fun rgbaToI420(rgba: ByteArray, width: Int, height: Int, outW: Int, outH: Int, out: ByteArray) {
        val ySize = outW * outH
        val cw = outW / 2
        val ch = outH / 2
        for (y in 0 until outH) {
            val sy = (y.toLong() * height / outH).toInt().coerceIn(0, height - 1)
            val row = y * outW
            val srow = sy * width
            for (x in 0 until outW) {
                val sx = (x.toLong() * width / outW).toInt().coerceIn(0, width - 1)
                val o = (srow + sx) * 4
                val r = rgba[o].toInt() and 0xFF
                val g = rgba[o + 1].toInt() and 0xFF
                val b = rgba[o + 2].toInt() and 0xFF
                val yv = ((66 * r + 129 * g + 25 * b + 128) shr 8) + 16
                out[row + x] = clampByte(yv)
            }
        }
        for (cy in 0 until ch) {
            val sy = ((cy * 2 + 1).toLong() * height / outH).toInt().coerceIn(0, height - 1)
            for (cx in 0 until cw) {
                val sx = ((cx * 2 + 1).toLong() * width / outW).toInt().coerceIn(0, width - 1)
                val o = (sy * width + sx) * 4
                val r = rgba[o].toInt() and 0xFF
                val g = rgba[o + 1].toInt() and 0xFF
                val b = rgba[o + 2].toInt() and 0xFF
                val u = ((-38 * r - 74 * g + 112 * b + 128) shr 8) + 128
                val v = ((112 * r - 94 * g - 18 * b + 128) shr 8) + 128
                out[ySize + cy * cw + cx] = clampByte(u)
                out[ySize + cw * ch + cy * cw + cx] = clampByte(v)
            }
        }
    }

    private fun copyI420ToImage(yuv: ByteArray, w: Int, h: Int, image: Image) {
        val ySize = w * h
        val cw = w / 2
        val ch = h / 2
        val planes = image.planes
        writePlane(planes[0], yuv, 0, w, h)
        writePlane(planes[1], yuv, ySize, cw, ch)
        writePlane(planes[2], yuv, ySize + cw * ch, cw, ch)
    }

    private fun writePlane(plane: Image.Plane, src: ByteArray, offset: Int, cols: Int, rows: Int) {
        val buf = plane.buffer
        val rowStride = plane.rowStride
        val pixelStride = plane.pixelStride
        for (r in 0 until rows) {
            val base = r * rowStride
            val srow = offset + r * cols
            for (c in 0 until cols) {
                buf.position(base + c * pixelStride)
                buf.put(src[srow + c])
            }
        }
    }
}
