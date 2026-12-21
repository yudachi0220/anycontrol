package com.anycontrol.model

/**
 * Pending phone-side verification gate: set when a locked host wants the saved
 * credential sent; the UI shows a biometric/device-credential prompt and calls
 * the ViewModel to confirm (send) or cancel.
 */
data class UnlockGate(
    val devId: String,
    val secret: String,
    val isPin: Boolean,
)