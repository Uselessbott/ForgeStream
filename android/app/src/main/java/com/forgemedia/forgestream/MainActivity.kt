package com.forgemedia.forgestream

import android.content.Intent
import android.os.Bundle
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import androidx.activity.ComponentActivity

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(48, 48, 48, 48)
            setBackgroundColor(0xFF0B0D10.toInt())
        }

        fun label(text: String, size: Float = 16f, color: Int = 0xFFF3F5F7.toInt()): TextView {
            return TextView(this).apply {
                this.text = text
                textSize = size
                setTextColor(color)
            }
        }

        val status = label("Ready. Native Rust UI can be launched below. Media3 player is available for stream URLs.", 14f)
        val urlInput = EditText(this).apply {
            hint = "Paste stream URL (HLS/DASH/MP4) for playback test"
            setHintTextColor(0xFF88929D.toInt())
            setTextColor(0xFFF3F5F7.toInt())
            setBackgroundColor(0xFF14181D.toInt())
            setPadding(24, 20, 24, 20)
        }

        val openNative = Button(this).apply {
            text = "Open Native ForgeStream UI"
            isFocusable = true
            setOnClickListener {
                try {
                    startActivity(Intent(this@MainActivity, android.app.NativeActivity::class.java))
                } catch (e: Exception) {
                    status.text = "Native UI launch failed: ${e.message}"
                }
            }
        }

        val playUrl = Button(this).apply {
            text = "Play URL in Media3"
            isFocusable = true
            setOnClickListener {
                val url = urlInput.text?.toString()?.trim().orEmpty()
                if (url.isEmpty()) {
                    status.text = "Enter a stream URL first."
                    return@setOnClickListener
                }
                startActivity(Intent(this@MainActivity, PlayerActivity::class.java).apply {
                    putExtra(PlayerActivity.EXTRA_STREAM_URL, url)
                    putExtra(PlayerActivity.EXTRA_TITLE, "ForgeStream Playback")
                })
            }
        }

        val openExample = Button(this).apply {
            text = "Play Sample HLS"
            isFocusable = true
            setOnClickListener {
                val sample = "https://test-streams.mux.dev/x36xhzz/x36xhzz.m3u8"
                urlInput.setText(sample)
                startActivity(Intent(this@MainActivity, PlayerActivity::class.java).apply {
                    putExtra(PlayerActivity.EXTRA_STREAM_URL, sample)
                    putExtra(PlayerActivity.EXTRA_TITLE, "Sample HLS")
                })
            }
        }

        root.addView(label("FORGESTREAM", 28f, 0xFF7CF2C8.toInt()))
        root.addView(label("Android TV / Google TV • Rust core + Slint UI + Media3 playback", 14f, 0xFFA8B0BA.toInt()))
        root.addView(label(" ", 8f))
        root.addView(status)
        root.addView(label(" ", 8f))
        root.addView(urlInput)
        root.addView(label(" ", 8f))
        root.addView(openNative)
        root.addView(playUrl)
        root.addView(openExample)
        root.addView(label(" ", 12f))
        root.addView(label("No ads • No analytics • No tracking • No account required", 12f, 0xFFA8B0BA.toInt()))
        setContentView(root)
    }
}
