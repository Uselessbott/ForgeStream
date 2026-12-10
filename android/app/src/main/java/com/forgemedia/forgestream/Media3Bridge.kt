package com.forgemedia.forgestream

import android.content.Context
import android.content.Intent

object Media3Bridge {
    fun playUrl(context: Context, url: String, title: String = "ForgeStream") {
        val intent = Intent(context, PlayerActivity::class.java).apply {
            putExtra(PlayerActivity.EXTRA_STREAM_URL, url)
            putExtra(PlayerActivity.EXTRA_TITLE, title)
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        context.startActivity(intent)
    }
}
