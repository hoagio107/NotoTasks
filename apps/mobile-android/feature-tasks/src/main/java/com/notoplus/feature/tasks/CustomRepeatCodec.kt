package com.notoplus.feature.tasks

internal data class CustomRepeatDraft(
    val unit: String = "Week",
    val interval: Int = 1,
    val isLunar: Boolean = false,
    val skipWeekends: Boolean = false,
    val weekDays: Set<Int> = setOf(1),
    val monthMode: String = "each",
    val monthDays: Set<Int> = setOf(1),
    val monthPos: Int = 1,
    val monthPosDay: Int = 1,
    val yearMode: String = "each",
    val yearDates: List<Pair<Int, Int>> = listOf(1 to 1),
    val yearOnTheMonth: Int = 1,
    val yearOnThePos: Int = 1,
    val yearOnTheDay: Int = 1,
    val endMode: String = "never",
    val endDateMs: Long? = null,
    val endOccurrences: Int = 10,
)

/**
 * Pure Kotlin codec for Rust `RepeatConfig` camelCase JSON (works on Android and JVM tests without `org.json`).
 */
internal object CustomRepeatCodec {
    private val STR_UNIT = Regex("\"repeatUnit\"\\s*:\\s*\"([A-Za-z]+)\"")
    private val INT_INTERVAL = Regex("\"repeatInterval\"\\s*:\\s*(-?\\d+)")
    private val STR_CAL = Regex("\"calendarType\"\\s*:\\s*\"([A-Za-z]+)\"")
    private val BOOL_SKIP_WK = Regex("\"skipWeekends\"\\s*:\\s*(true|false)", RegexOption.IGNORE_CASE)
    private val ARR_WEEK_DAYS = Regex("\"selectedWeekDays\"\\s*:\\s*\\[([^\\]]*)\\]")
    private val STR_MONTH_MODE = Regex("\"monthRepeatMode\"\\s*:\\s*\"([a-z_]+)\"")
    private val ARR_MONTH_DAYS = Regex("\"selectedMonthDays\"\\s*:\\s*\\[([^\\]]*)\\]")
    private val OBJ_ON_THE = Regex("\"monthOnTheRows\"\\s*:\\s*\\[\\s*\\{([^}]*)\\}")
    private val STR_YEAR_MODE = Regex("\"yearRepeatMode\"\\s*:\\s*\"([a-z_]+)\"")
    private val OBJ_YEAR_ON_THE = Regex("\"yearOnTheRows\"\\s*:\\s*\\[\\s*\\{([^}]*)\\}")
    private val INT_POS = Regex("\"position\"\\s*:\\s*(-?\\d+)")
    private val INT_DAY = Regex("\"day\"\\s*:\\s*(-?\\d+)")
    private val OBJ_YEAR_ROW = Regex("\\{([^}]*)\\}")
    private val INT_MONTH = Regex("\"month\"\\s*:\\s*(\\d+)")
    private val ARR_DAYS = Regex("\"days\"\\s*:\\s*\\[([^\\]]*)\\]")
    private val STR_END_MODE = Regex("\"endMode\"\\s*:\\s*\"([a-z]+)\"")
    private val LONG_END_DATE = Regex("\"endDate\"\\s*:\\s*(-?\\d+)")
    private val INT_END_OCC = Regex("\"endOccurrences\"\\s*:\\s*(\\d+)")
    private val INT_TOKEN = Regex("-?\\d+")

    fun parse(json: String?): CustomRepeatDraft {
        val raw = json?.trim().orEmpty()
        if (raw.isEmpty() || !raw.startsWith("{")) return CustomRepeatDraft()
        val unit = when (STR_UNIT.find(raw)?.groupValues?.getOrNull(1)?.lowercase()) {
            "week" -> "Week"
            "month" -> "Month"
            "year" -> "Year"
            else -> "Day"
        }
        val interval = INT_INTERVAL.find(raw)?.groupValues?.getOrNull(1)?.toIntOrNull()?.coerceIn(1, 99) ?: 1
        val isLunar = STR_CAL.find(raw)?.groupValues?.getOrNull(1)?.equals("lunar", ignoreCase = true) == true
        val skipWk = BOOL_SKIP_WK.find(raw)?.groupValues?.getOrNull(1)?.equals("true", ignoreCase = true) == true
        val weekDays = parseIntSet(ARR_WEEK_DAYS.find(raw)?.groupValues?.getOrNull(1))
            .filter { it in 0..6 }
            .toSet()
            .ifEmpty { setOf(1) }
        val monthMode = if (STR_MONTH_MODE.find(raw)?.groupValues?.getOrNull(1) == "on_the") "on_the" else "each"
        val maxDay = if (isLunar) 30 else 31
        val monthDays = parseIntSet(ARR_MONTH_DAYS.find(raw)?.groupValues?.getOrNull(1))
            .map { it.coerceIn(1, maxDay) }
            .toSet()
            .ifEmpty { setOf(1) }
        val onTheBody = OBJ_ON_THE.find(raw)?.groupValues?.getOrNull(1).orEmpty()
        val monthPos = INT_POS.find(onTheBody)?.groupValues?.getOrNull(1)?.toIntOrNull()
            ?.takeIf { it in setOf(1, 2, 3, 4, -1) } ?: 1
        val monthPosDay = INT_DAY.find(onTheBody)?.groupValues?.getOrNull(1)?.toIntOrNull()
            ?.coerceIn(0, 6) ?: 1
        val yearMode = if (STR_YEAR_MODE.find(raw)?.groupValues?.getOrNull(1) == "on_the") "on_the" else "each"
        val yearDates = parseYearDates(raw, maxDay).ifEmpty { listOf(1 to 1) }
        val yearOnTheBody = OBJ_YEAR_ON_THE.find(raw)?.groupValues?.getOrNull(1).orEmpty()
        val yearOnTheMonth = INT_MONTH.find(yearOnTheBody)?.groupValues?.getOrNull(1)?.toIntOrNull()?.coerceIn(1, 12) ?: 1
        val yearOnThePos = INT_POS.find(yearOnTheBody)?.groupValues?.getOrNull(1)?.toIntOrNull()
            ?.takeIf { it in setOf(1, 2, 3, 4, -1) } ?: 1
        val yearOnTheDay = INT_DAY.find(yearOnTheBody)?.groupValues?.getOrNull(1)?.toIntOrNull()?.coerceIn(0, 6) ?: 1
        val endMode = when (STR_END_MODE.find(raw)?.groupValues?.getOrNull(1)?.lowercase()) {
            "date" -> "date"
            "occurrences" -> "occurrences"
            else -> "never"
        }
        val endDateMs = LONG_END_DATE.find(raw)?.groupValues?.getOrNull(1)?.toLongOrNull()
        val endOcc = INT_END_OCC.find(raw)?.groupValues?.getOrNull(1)?.toIntOrNull()?.coerceIn(1, 999) ?: 10

        return CustomRepeatDraft(
            unit = unit,
            interval = interval,
            isLunar = isLunar,
            skipWeekends = skipWk,
            weekDays = weekDays,
            monthMode = monthMode,
            monthDays = monthDays,
            monthPos = monthPos,
            monthPosDay = monthPosDay,
            yearMode = yearMode,
            yearDates = yearDates,
            yearOnTheMonth = yearOnTheMonth,
            yearOnThePos = yearOnThePos,
            yearOnTheDay = yearOnTheDay,
            endMode = endMode,
            endDateMs = endDateMs,
            endOccurrences = endOcc,
        )
    }

    fun encode(draft: CustomRepeatDraft): String {
        val unit = when (draft.unit) {
            "Day", "Week", "Month", "Year" -> draft.unit
            else -> "Day"
        }
        val maxDay = if (draft.isLunar) 30 else 31
        val fields = ArrayList<String>()
        fields.add("\"repeatUnit\":\"$unit\"")
        fields.add("\"repeatInterval\":${draft.interval.coerceIn(1, 99)}")
        if (draft.isLunar && (unit == "Month" || unit == "Year")) {
            fields.add("\"calendarType\":\"lunar\"")
        }
        if (unit == "Day" && draft.skipWeekends) {
            fields.add("\"skipWeekends\":true")
        }
        if (unit == "Week" && draft.weekDays.isNotEmpty()) {
            val days = draft.weekDays.filter { it in 0..6 }.distinct().sorted().joinToString(",")
            if (days.isNotEmpty()) fields.add("\"selectedWeekDays\":[$days]")
        }
        if (unit == "Month") {
            val mode = if (draft.monthMode == "on_the") "on_the" else "each"
            fields.add("\"monthRepeatMode\":\"$mode\"")
            if (mode == "on_the") {
                val pos = if (draft.monthPos in setOf(1, 2, 3, 4, -1)) draft.monthPos else 1
                val day = draft.monthPosDay.coerceIn(0, 6)
                fields.add("\"monthOnTheRows\":[{\"id\":\"m-1\",\"position\":$pos,\"day\":$day}]")
            } else if (draft.monthDays.isNotEmpty()) {
                val days = draft.monthDays.map { it.coerceIn(1, maxDay) }.distinct().sorted().joinToString(",")
                fields.add("\"selectedMonthDays\":[$days]")
            }
        }
        if (unit == "Year") {
            val yMode = if (draft.yearMode == "on_the") "on_the" else "each"
            fields.add("\"yearRepeatMode\":\"$yMode\"")
            if (yMode == "on_the") {
                val month = draft.yearOnTheMonth.coerceIn(1, 12)
                val pos = if (draft.yearOnThePos in setOf(1, 2, 3, 4, -1)) draft.yearOnThePos else 1
                val day = draft.yearOnTheDay.coerceIn(0, 6)
                fields.add("\"yearOnTheRows\":[{\"id\":\"y-1\",\"month\":$month,\"position\":$pos,\"day\":$day}]")
            } else if (draft.yearDates.isNotEmpty()) {
                val byMonth = draft.yearDates.groupBy(
                    { it.first.coerceIn(1, 12) },
                    { it.second.coerceIn(1, maxDay) },
                )
                val rows = byMonth.entries.sortedBy { it.key }.mapIndexed { idx, (month, days) ->
                    val dList = days.distinct().sorted().joinToString(",")
                    "{\"id\":\"y-${idx + 1}\",\"month\":$month,\"days\":[$dList]}"
                }
                fields.add("\"yearEachRows\":[${rows.joinToString(",")}]")
            }
        }
        if (draft.endMode == "date" && draft.endDateMs != null) {
            fields.add("\"endMode\":\"date\"")
            fields.add("\"endDate\":${draft.endDateMs}")
        } else if (draft.endMode == "occurrences") {
            fields.add("\"endMode\":\"occurrences\"")
            fields.add("\"endOccurrences\":${draft.endOccurrences.coerceIn(1, 999)}")
        }
        return "{${fields.joinToString(",")}}"
    }

    private fun parseIntSet(csv: String?): Set<Int> {
        if (csv.isNullOrBlank()) return emptySet()
        return INT_TOKEN.findAll(csv).mapNotNull { it.value.toIntOrNull() }.toSet()
    }

    private fun parseYearDates(raw: String, maxDay: Int): List<Pair<Int, Int>> {
        val rowsBody = extractBracketArray(raw, "yearEachRows") ?: return emptyList()
        val out = ArrayList<Pair<Int, Int>>()
        for (match in OBJ_YEAR_ROW.findAll(rowsBody)) {
            val body = match.groupValues[1]
            val month = INT_MONTH.find(body)?.groupValues?.getOrNull(1)?.toIntOrNull()?.coerceIn(1, 12) ?: continue
            val daysStr = ARR_DAYS.find(body)?.groupValues?.getOrNull(1) ?: continue
            for (d in parseIntSet(daysStr)) {
                out.add(month to d.coerceIn(1, maxDay))
            }
        }
        return out.distinct()
    }

    private fun extractBracketArray(raw: String, key: String): String? {
        val keyIdx = raw.indexOf("\"$key\"")
        if (keyIdx < 0) return null
        val start = raw.indexOf('[', keyIdx)
        if (start < 0) return null
        var depth = 0
        for (i in start until raw.length) {
            when (raw[i]) {
                '[' -> depth++
                ']' -> {
                    depth--
                    if (depth == 0) return raw.substring(start + 1, i)
                }
            }
        }
        return null
    }
}
