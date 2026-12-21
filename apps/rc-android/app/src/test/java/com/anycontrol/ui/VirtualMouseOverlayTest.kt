package com.anycontrol.ui

import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import androidx.test.ext.junit.runners.AndroidJUnit4

/**
 * JVM self-test (Robolectric + Compose UI test) for the UU-style virtual mouse.
 * Structural regression only; touch-injection tests stay off-device (Robolectric
 * does not dispatch touches into nested Compose pointerInput nodes in this version).
 */
@RunWith(AndroidJUnit4::class)
@Config(sdk = [34], qualifiers = "w480dp-h800dp-xhdpi")
class VirtualMouseOverlayTest {

    @get:Rule
    val rule = createComposeRule()

    private fun setContent() {
        rule.setContent {
            VirtualMouseOverlay(
                onExit = { },
                onWidgetTL = { },
                onButton = { _, _ -> },
                onWheel = { },
                onStickDelta = { _, _ -> },
            )
        }
        rule.waitForIdle()
    }

    @Test
    fun widgetCompose() {
        setContent()
        for (tag in listOf("vm-widget", "vm-l", "vm-wheel", "vm-r", "vm-exit")) {
            rule.onNodeWithTag(tag).fetchSemanticsNode()
        }
    }
}