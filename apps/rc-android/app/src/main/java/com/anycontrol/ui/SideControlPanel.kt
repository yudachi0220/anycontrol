package com.anycontrol.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.DesktopWindows
import androidx.compose.material.icons.rounded.Keyboard
import androidx.compose.material.icons.rounded.KeyboardAlt
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.foundation.shape.RoundedCornerShape

/** Right-edge side panel: win-desktop shortcut, phone IME toggle, full keyboard toggle.
 *  Restored verbatim (minus the removed combos button) from pre-refactor source.
 */
@Composable
fun SideControlPanel(
    open: Boolean,
    onToggle: () -> Unit,
    phoneKeyboardOn: Boolean,
    pcKeyboardOn: Boolean,
    isEn: Boolean,
    onWinD: () -> Unit,
    onPhoneKeyboard: () -> Unit,
    onPcKeyboard: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val bg = Color(0xD9101318)
    Box(modifier = modifier) {
        // Edge handle, always visible.
        Box(
            modifier = Modifier
                .align(Alignment.CenterEnd)
                .size(width = 14.dp, height = 84.dp)
                .clip(RoundedCornerShape(topStart = 8.dp, bottomStart = 8.dp))
                .background(bg)
                .pointerInput(Unit) { detectTapGestures { onToggle() } },
            contentAlignment = Alignment.Center,
        ) {
            Text(if (open) "›" else "‹", color = Color.White, fontSize = 14.sp)
        }
        AnimatedVisibility(
            visible = open,
            enter = fadeIn() + slideInHorizontally(initialOffsetX = { it }),
            exit = fadeOut() + slideOutHorizontally(targetOffsetX = { it }),
            modifier = Modifier.align(Alignment.CenterEnd),
        ) {
            Column(
                modifier = Modifier
                    .padding(end = 16.dp)
                    .clip(RoundedCornerShape(16.dp))
                    .background(bg)
                    .padding(vertical = 10.dp, horizontal = 8.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                PanelButton(icon = Icons.Rounded.DesktopWindows, label = if (isEn) "Desktop" else "回桌面", active = false) { onWinD() }
                PanelButton(icon = Icons.Rounded.Keyboard, label = if (isEn) "Phone kb" else "手机键盘", active = phoneKeyboardOn) { onPhoneKeyboard() }
                PanelButton(icon = Icons.Rounded.KeyboardAlt, label = if (isEn) "PC kb" else "全键盘", active = pcKeyboardOn) { onPcKeyboard() }
            }
        }
    }
}

@Composable
private fun PanelButton(icon: ImageVector, label: String, active: Boolean, onClick: () -> Unit) {
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        modifier = Modifier
            .clip(RoundedCornerShape(12.dp))
            .background(if (active) Color(0xFF2E4B66) else Color.Transparent)
            .pointerInput(Unit) { detectTapGestures { onClick() } }
            .padding(horizontal = 6.dp, vertical = 4.dp),
    ) {
        Icon(
            icon,
            contentDescription = label,
            tint = if (active) Color.White else Color(0xFFB8C4CE),
            modifier = Modifier.size(22.dp),
        )
        Text(label, color = if (active) Color.White else Color(0xFFB8C4CE), fontSize = 10.sp)
    }
}