package com.notoplus.feature.alarm

import uniffi.notoplus_mobile_ffi.FocusSessionDto

enum class PomodoroMode(val defaultMinutes: Int) {
    FOCUS(25),
    SHORT_BREAK(5),
    LONG_BREAK(15),
    ;

    companion object {
        fun fromWire(raw: String?): PomodoroMode =
            entries.firstOrNull { it.name == raw } ?: FOCUS
    }
}

enum class PomodoroStatus {
    IDLE,
    RUNNING,
    PAUSED,
    ;

    companion object {
        fun fromWire(raw: String?): PomodoroStatus =
            entries.firstOrNull { it.name == raw } ?: IDLE
    }
}

data class PomodoroState(
    val mode: PomodoroMode = PomodoroMode.FOCUS,
    val status: PomodoroStatus = PomodoroStatus.IDLE,
    val focusMinutes: Int = PomodoroMode.FOCUS.defaultMinutes,
    val totalSeconds: Int = PomodoroMode.FOCUS.defaultMinutes * 60,
    val remainingSeconds: Int = PomodoroMode.FOCUS.defaultMinutes * 60,
    val endAtMs: Long = 0L,
    val startedAtMs: Long = 0L,
    val attachedTaskId: String? = null,
    val attachedTaskTitle: String? = null,
    val completedCycles: Int = 0,
) {
    fun effectiveRemainingSeconds(nowMs: Long = System.currentTimeMillis()): Int =
        if (status == PomodoroStatus.RUNNING && endAtMs > 0L) {
            ((endAtMs - nowMs + 999L) / 1000L).toInt().coerceIn(0, totalSeconds.coerceAtLeast(1))
        } else {
            remainingSeconds.coerceIn(0, totalSeconds.coerceAtLeast(1))
        }

    fun progressFraction(nowMs: Long = System.currentTimeMillis()): Float {
        val total = totalSeconds.coerceAtLeast(1)
        val rem = effectiveRemainingSeconds(nowMs)
        return ((total - rem).toFloat() / total.toFloat()).coerceIn(0f, 1f)
    }

    fun modeDurationMinutes(target: PomodoroMode = mode): Int = when (target) {
        PomodoroMode.FOCUS -> focusMinutes.coerceIn(1, 120)
        PomodoroMode.SHORT_BREAK -> PomodoroMode.SHORT_BREAK.defaultMinutes
        PomodoroMode.LONG_BREAK -> PomodoroMode.LONG_BREAK.defaultMinutes
    }
}

data class FocusSessionRecord(
    val id: String,
    val startedAtMs: Long,
    val endedAtMs: Long,
    val durationMinutes: Int,
    val taskId: String?,
    val taskTitle: String?,
) {
    fun toFfiDto(): FocusSessionDto = FocusSessionDto(
        id = id,
        taskId = taskId,
        label = taskTitle.orEmpty(),
        startedAtMs = startedAtMs,
        endedAtMs = endedAtMs,
        durationMinutes = durationMinutes.coerceIn(1, 720).toUInt(),
        isStopwatch = false,
    )

    companion object {
        fun fromFfiDto(dto: FocusSessionDto): FocusSessionRecord = FocusSessionRecord(
            id = dto.id,
            startedAtMs = dto.startedAtMs,
            endedAtMs = dto.endedAtMs,
            durationMinutes = dto.durationMinutes.toInt().coerceAtLeast(1),
            taskId = dto.taskId?.ifBlank { null },
            taskTitle = dto.label.ifBlank { null },
        )
    }
}

/**
 * Pure Kotlin serializer for focus session history (works on Android and JVM tests without `org.json`).
 */
object FocusSessionCodec {
    private const val FIELD_SEP = "\t"

    fun encode(records: List<FocusSessionRecord>): String =
        records.joinToString("\n") { rec ->
            listOf(
                escape(rec.id),
                rec.startedAtMs.toString(),
                rec.endedAtMs.toString(),
                rec.durationMinutes.toString(),
                escape(rec.taskId.orEmpty()),
                escape(rec.taskTitle.orEmpty()),
            ).joinToString(FIELD_SEP)
        }

    fun decode(raw: String?): List<FocusSessionRecord> {
        if (raw.isNullOrBlank()) return emptyList()
        val out = ArrayList<FocusSessionRecord>()
        for (line in raw.lineSequence()) {
            if (line.isBlank()) continue
            val parts = line.split(FIELD_SEP)
            if (parts.size < 6) continue
            val id = unescape(parts[0])
            if (id.isBlank()) continue
            val started = parts[1].toLongOrNull() ?: continue
            val ended = parts[2].toLongOrNull() ?: continue
            val duration = parts[3].toIntOrNull()?.coerceIn(1, 360) ?: continue
            val taskId = unescape(parts[4]).ifBlank { null }
            val taskTitle = unescape(parts[5]).ifBlank { null }
            out.add(FocusSessionRecord(id, started, ended, duration, taskId, taskTitle))
        }
        return out
    }

    private fun escape(value: String): String =
        value.replace("\\", "\\\\").replace("\t", "\\t").replace("\n", "\\n").replace("\r", "")

    private fun unescape(value: String): String {
        val sb = StringBuilder(value.length)
        var i = 0
        while (i < value.length) {
            val ch = value[i]
            if (ch == '\\' && i + 1 < value.length) {
                when (value[i + 1]) {
                    't' -> sb.append('\t')
                    'n' -> sb.append('\n')
                    '\\' -> sb.append('\\')
                    else -> sb.append(value[i + 1])
                }
                i += 2
            } else {
                sb.append(ch)
                i += 1
            }
        }
        return sb.toString()
    }
}
