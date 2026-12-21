package com.anycontrol.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.anycontrol.R
import kotlinx.coroutines.delay
import kotlin.math.abs
import kotlin.math.roundToInt

// UU-style virtual mouse. Gesture model (audited): pointer-event positions are LOCAL to
// the receiving node; a moving node's local delta self-cancels (finger delta - node delta)
// => lag/overshoot. So each draggable piece tracks the finger in ROOT space as
// (its own onGloballyPositioned root TL) + (event local position), and feeds the delta to
// moveByRoot. No full-screen capture layer => top toolbar stays clickable. Cursor binds
// absolutely to widget TL (+28dp outside).
private val uuFill = Color(0x33808A99)
private val uuOutline = Color(0xCCB8C2CC)
private val uuActive = Color(0xFF3B82F6)
private val pieceShape = RoundedCornerShape(10.dp)

@Composable
fun VirtualMouseOverlay(
    onExit: () -> Unit,
    onWidgetTL: (Offset) -> Unit,
    onButton: (Int, Boolean) -> Unit,
    onWheel: (Int) -> Unit,
    onStickDelta: (Float, Float) -> Unit,
    initialPos: Offset = Offset.Zero,
    onSavePos: (Offset) -> Unit = {},
    modifier: Modifier = Modifier,
) {
    val density = LocalDensity.current
    val widgetWpx = with(density) { 116.dp.roundToPx() }
    val widgetHpx = with(density) { 150.dp.roundToPx() }
    val floatSizePx = with(density) { 40.dp.roundToPx() }
    val cursorOffPx = with(density) { (-28).dp.roundToPx() }.toFloat()
    val stickRangePx = with(density) { 40.dp.roundToPx() }.toFloat()

    var expanded by rememberSaveable { mutableStateOf(true) }
    var pos by remember { mutableStateOf(initialPos) }
    var parentSize by remember { mutableStateOf(IntSize.Zero) }
    var rootTL by remember { mutableStateOf<Offset?>(null) }
    var leftHeld by remember { mutableStateOf(false) }
    var rightHeld by remember { mutableStateOf(false) }
    var bodyTL by remember { mutableStateOf<Offset?>(null) }
    var floatTL by remember { mutableStateOf<Offset?>(null) }
    var wheelDown by remember { mutableStateOf(false) }
    var wheelMoved by remember { mutableStateOf(false) }
    var crossActive by remember { mutableStateOf(false) }
    var crossDown by remember { mutableStateOf(Offset.Zero) }
    var stickVec by remember { mutableStateOf(Offset.Zero) }
    var wheelAccum by remember { mutableStateOf(0f) }

    // 任何退出路径（✕/工具栏/切模式）卸载时都存位置：记忆不漏路径。
    val latestPos by rememberUpdatedState(pos)
    DisposableEffect(Unit) {
        onDispose { onSavePos(latestPos) }
    }

    fun emitTL() {
        val r = rootTL ?: return
        onWidgetTL(r + pos + Offset(cursorOffPx, cursorOffPx))
    }

    // 根空间位移入口：各拖动块上报根坐标增量，零反馈。
    fun moveByRoot(d: Offset) {
        val w = if (expanded) widgetWpx else floatSizePx
        val h = if (expanded) widgetHpx else floatSizePx
        val max = Offset(
            (parentSize.width - w).coerceAtLeast(0).toFloat(),
            (parentSize.height - h).coerceAtLeast(0).toFloat(),
        )
        pos = clampOffset(pos + d, Offset.Zero, max)
        emitTL()
    }

    LaunchedEffect(parentSize, expanded) {
        if (pos == Offset.Zero && parentSize.width > 0) {
            pos = Offset(
                ((parentSize.width - widgetWpx) / 2f),
                ((parentSize.height - widgetHpx) / 2f),
            )
        }
        emitTL()
    }

    LaunchedEffect(wheelDown) {
        if (wheelDown) {
            delay(250)
            if (wheelDown && !wheelMoved && !crossActive) {
                crossActive = true
                onButton(2, true)
            }
        }
    }

    Box(
        modifier = modifier
            .fillMaxSize()
            .onGloballyPositioned {
                parentSize = it.size
                rootTL = it.positionInRoot()
            },
    ) {
        if (expanded) {
            Column(
                modifier = Modifier
                    .align(Alignment.TopStart)
                    .offset { IntOffset(pos.x.roundToInt(), pos.y.roundToInt()) }
                    .width(116.dp)
                    .alpha(if (crossActive) 0f else 1f)
                    .testTag("vm-widget"),
                verticalArrangement = Arrangement.spacedBy(5.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(5.dp),
                ) {
                    HoldPiece(
                        modifier = Modifier.weight(1f),
                        tag = "vm-l",
                        held = leftHeld,
                        onRootDelta = { d -> moveByRoot(d) },
                    ) { pressed ->
                        leftHeld = pressed
                        onButton(0, pressed)
                    }
                    Box(
                        modifier = Modifier
                            .width(26.dp)
                            .height(78.dp)
                            .clip(pieceShape)
                            .background(if (crossActive) uuActive else uuFill, pieceShape)
                            .border(1.dp, uuOutline, pieceShape)
                            .testTag("vm-wheel")
                            .pointerInput(Unit) {
                                awaitEachGesture {
                                    val down = awaitFirstDown(requireUnconsumed = false)
                                    down.consume()
                                    wheelDown = true
                                    wheelMoved = false
                                    crossDown = down.position
                                    stickVec = Offset.Zero
                                    var lastY = down.position.y
                                    var up = false
                                    while (!up) {
                                        val ev = awaitPointerEvent()
                                        val ch = ev.changes.first()
                                        val dy = ch.position.y - lastY
                                        if (abs(dy) > 10f) wheelMoved = true
                                        lastY = ch.position.y
                                        if (crossActive) {
                                            val v = (ch.position - crossDown) / stickRangePx
                                            stickVec = Offset(v.x.coerceIn(-1f, 1f), v.y.coerceIn(-1f, 1f))
                                            onStickDelta(stickVec.x, stickVec.y)
                                        } else {
                                            wheelAccum += dy
                                            while (abs(wheelAccum) >= 30f) {
                                                onWheel(if (wheelAccum > 0) -1 else 1)
                                                wheelAccum -= if (wheelAccum > 0) 30f else -30f
                                            }
                                        }
                                        up = ev.changes.all { !it.pressed }
                                    }
                                    wheelDown = false
                                    if (crossActive) {
                                        crossActive = false
                                        onButton(2, false)
                                    }
                                }
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Image(
                            painter = painterResource(R.drawable.uu_p_roller),
                            contentDescription = "wheel",
                            modifier = Modifier.size(width = 14.dp, height = 20.dp),
                        )
                    }
                    HoldPiece(
                        modifier = Modifier.weight(1f),
                        tag = "vm-r",
                        held = rightHeld,
                        onRootDelta = { d -> moveByRoot(d) },
                    ) { pressed ->
                        rightHeld = pressed
                        onButton(1, pressed)
                    }
                }
                // 本体块：拖动=移动控件（根空间增量）；右上=退出。
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(67.dp)
                        .clip(pieceShape)
                        .background(uuFill, pieceShape)
                        .border(1.dp, uuOutline, pieceShape)
                        .testTag("vm-body")
                        .onGloballyPositioned { bodyTL = it.positionInRoot() }
                        .pointerInput(Unit) {
                            var lastF: Offset? = null
                            awaitEachGesture {
                                val down = awaitFirstDown(requireUnconsumed = false)
                                down.consume()
                                lastF = null
                                var up = false
                                while (!up) {
                                    val ev = awaitPointerEvent()
                                    val ch = ev.changes.first()
                                    val t = bodyTL
                                    if (t != null) {
                                        val f = t + ch.position
                                        val p = lastF
                                        lastF = f
                                        if (p != null) {
                                            val d = f - p
                                            if (d != Offset.Zero) moveByRoot(d)
                                        }
                                    }
                                    up = ev.changes.all { !it.pressed }
                                }
                            }
                        },
                ) {
                    Box(
                        modifier = Modifier
                            .align(Alignment.TopEnd)
                            .padding(6.dp)
                            .size(22.dp)
                            .clip(CircleShape)
                            .background(Color.Black.copy(alpha = 0.35f))
                            .testTag("vm-exit")
                            .pointerInput(Unit) { detectTapGestures { onSavePos(pos); onExit() } },
                        contentAlignment = Alignment.Center,
                    ) {
                        Text("✕", color = Color.White, fontSize = 11.sp)
                    }
                }
            }
            if (crossActive) {
                Box(
                    modifier = Modifier
                        .align(Alignment.TopStart)
                        .offset { IntOffset(pos.x.roundToInt(), pos.y.roundToInt()) }
                        .size(width = 116.dp, height = 78.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Canvas(modifier = Modifier.fillMaxSize()) {
                        val cx = size.width / 2f
                        val cy = size.height / 2f
                        val line = Color.White.copy(alpha = 0.6f)
                        drawLine(line, Offset(cx - 36f, cy), Offset(cx + 36f, cy), 2f)
                        drawLine(line, Offset(cx, cy - 36f), Offset(cx, cy + 36f), 2f)
                        val k = Offset(cx + stickVec.x * 40f, cy + stickVec.y * 40f)
                        drawCircle(uuActive.copy(alpha = 0.9f), 16f, k)
                        drawCircle(Color.White, 16f, k, style = Stroke(2f))
                    }
                }
            }
        } else {
            Box(
                modifier = Modifier
                    .align(Alignment.TopStart)
                    .offset { IntOffset(pos.x.roundToInt(), pos.y.roundToInt()) }
                    .size(40.dp)
                    .clip(CircleShape)
                    .background(uuFill)
                    .border(1.dp, uuOutline, CircleShape)
                    .testTag("vm-float")
                    .onGloballyPositioned { floatTL = it.positionInRoot() }
                    .pointerInput(Unit) {
                        var lastF: Offset? = null
                        awaitEachGesture {
                            val down = awaitFirstDown(requireUnconsumed = false)
                            down.consume()
                            val downPos = pos
                            lastF = null
                            var up = false
                            while (!up) {
                                val ev = awaitPointerEvent()
                                val ch = ev.changes.first()
                                val t = floatTL
                                if (t != null) {
                                    val f = t + ch.position
                                    val p = lastF
                                    lastF = f
                                    if (p != null) {
                                        val d = f - p
                                        if (d != Offset.Zero) moveByRoot(d)
                                    }
                                }
                                up = ev.changes.all { !it.pressed }
                            }
                            // 点按（pos 几乎没动）= 展开；拖过 = 保持收起。
                            if ((pos - downPos).getDistance() < 2f) expanded = true
                        }
                    },
                contentAlignment = Alignment.Center,
            ) {
                Image(
                    painter = painterResource(R.drawable.uu_p_mouse),
                    contentDescription = "mouse",
                    modifier = Modifier.size(20.dp),
                )
            }
        }
    }
}

@Composable
private fun HoldPiece(
    modifier: Modifier,
    tag: String,
    held: Boolean,
    onRootDelta: (Offset) -> Unit,
    onPress: (Boolean) -> Unit,
) {
    var tl by remember { mutableStateOf<Offset?>(null) }
    Box(
        modifier = modifier
            .height(78.dp)
            .clip(pieceShape)
            .background(if (held) uuActive else uuFill, pieceShape)
            .border(1.dp, uuOutline, pieceShape)
            .testTag(tag)
            .onGloballyPositioned { tl = it.positionInRoot() }
            .pointerInput(Unit) {
                var lastF: Offset? = null
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    down.consume()
                    onPress(true)
                    lastF = null
                    var up = false
                    while (!up) {
                        val ev = awaitPointerEvent()
                        val ch = ev.changes.first()
                        val t = tl
                        if (t != null) {
                            val f = t + ch.position
                            val p = lastF
                            lastF = f
                            if (p != null) {
                                val d = f - p
                                if (d != Offset.Zero) onRootDelta(d)
                            }
                        }
                        up = ev.changes.all { !it.pressed }
                    }
                    onPress(false)
                }
            },
        contentAlignment = Alignment.Center,
    ) { }
}

private fun clampOffset(v: Offset, lo: Offset, hi: Offset): Offset =
    Offset(v.x.coerceIn(lo.x, hi.x), v.y.coerceIn(lo.y, hi.y))
