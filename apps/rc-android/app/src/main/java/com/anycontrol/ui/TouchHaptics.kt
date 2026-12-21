package com.anycontrol.ui

import android.content.Context
import androidx.compose.runtime.compositionLocalOf
import com.anycontrol.input.VirtualGamepadHaptics
import com.anycontrol.model.FeedbackPrefs
import com.anycontrol.model.HapticLevel
import com.anycontrol.model.TouchMode

val LocalFeedbackPrefs = compositionLocalOf { FeedbackPrefs() }

internal fun holdRingRadiusDp(mode: TouchMode): Int = if (mode == TouchMode.Direct) 36 else 24

internal fun playTouchHaptic(
    context: Context,
    level: HapticLevel = HapticLevel.MEDIUM,
    preview: Boolean = false,
) {
    VirtualGamepadHaptics.play(context, level, preview)
}

internal fun previewTouchHaptic(context: Context, level: HapticLevel) {
    VirtualGamepadHaptics.play(context, level, preview = true)
}
