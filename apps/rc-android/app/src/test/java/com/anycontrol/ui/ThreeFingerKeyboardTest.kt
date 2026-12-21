package com.anycontrol.ui

import com.anycontrol.ui.ThreeFingerKeyboardAction.CloseBar
import com.anycontrol.ui.ThreeFingerKeyboardAction.OpenBarAndDirectIme
import com.anycontrol.ui.ThreeFingerKeyboardAction.OpenBarOnly
import org.junit.Assert.assertEquals
import org.junit.Test

class ThreeFingerKeyboardTest {
    @Test
    fun collapsedBarOpensWithDirectIme() {
        assertEquals(OpenBarAndDirectIme, resolveThreeFingerKeyboardAction(autoImeEnabled = true, inputBarOpen = false))
    }

    @Test
    fun openBarAlwaysClosesInOneStep() {
        assertEquals(CloseBar, resolveThreeFingerKeyboardAction(autoImeEnabled = true, inputBarOpen = true))
    }

    @Test
    fun preferenceOffOpensToolbarOnlyAndStillClosesWhenOpen() {
        assertEquals(OpenBarOnly, resolveThreeFingerKeyboardAction(autoImeEnabled = false, inputBarOpen = false))
        assertEquals(CloseBar, resolveThreeFingerKeyboardAction(autoImeEnabled = false, inputBarOpen = true))
    }

    @Test
    fun imeDismissIsImmediateOutsideModeSwitchWindow() {
        assertEquals(0L, imeDismissDelayMs(nowMs = 1000L, suppressUntilMs = 0L))
        assertEquals(0L, imeDismissDelayMs(nowMs = 1500L, suppressUntilMs = 1450L))
        assertEquals(200L, imeDismissDelayMs(nowMs = 1250L, suppressUntilMs = 1450L))
    }
}
