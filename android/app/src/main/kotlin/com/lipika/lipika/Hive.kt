package com.lipika.lipika

import org.json.JSONObject

class Slot(val id: String, val x: Float, val y: Float, val w: Float, val h: Float)

class Grid(val height: Float, val slots: List<Slot>)

class Placement(
    val mainGrid: String,
    val symbolsGrid: String,
    val symbolsScreen: String,
    val main: Map<String, String>,
    val symbols: Map<String, String>,
)

class Hive(json: JSONObject) {
    private val grids = json.getJSONObject("grid")
    private val basePlacements = json.optJSONObject("placement") ?: JSONObject()
    private val baseWheels = json.optJSONObject("wheel") ?: JSONObject()
    private var placements = basePlacements
    private var wheels = baseWheels
    private val size = json.getJSONObject("size")
    private val chakra = json.getJSONObject("chakra")

    val levels: Int = size.getInt("levels")
    val defaultLevel: Int = size.getInt("default_level")
    val startAngle: Float = chakra.getDouble("start_angle").toFloat()
    private val radiusPhone = chakra.getDouble("radius_phone").toFloat()
    private val radiusTablet = chakra.getDouble("radius_tablet").toFloat()
    val overflow: Float = chakra.optDouble("overflow", 0.0).toFloat()
    private val latinBase = size.getDouble("latin_base_key_height").toFloat()
    private val latinHeights = size.getJSONArray("latin_key_heights")

    fun radius(tablet: Boolean): Float = if (tablet) radiusTablet else radiusPhone

    fun setPacks(packs: List<JSONObject>) {
        placements = merged(basePlacements, packs.mapNotNull { it.optJSONObject("placement") })
        wheels = merged(baseWheels, packs.mapNotNull { it.optJSONObject("wheel") })
    }

    private fun merged(base: JSONObject, extra: List<JSONObject>): JSONObject {
        val out = JSONObject()
        for (table in listOf(base) + extra) {
            for (key in table.keys()) {
                out.put(key, table.get(key))
            }
        }
        return out
    }

    fun placement(layout: String): Placement? {
        val p = placements.optJSONObject(layout) ?: return null
        return Placement(
            p.getString("main_grid"),
            p.getString("symbols_grid"),
            p.getString("symbols_screen"),
            strings(p.getJSONObject("main")),
            strings(p.getJSONObject("symbols")),
        )
    }

    fun perKeyAngles(layout: String): Map<String, Float> {
        val table = wheels.optJSONObject(layout)?.optJSONObject("per_key") ?: return emptyMap()
        return table.keys().asSequence().associateWith { table.getDouble(it).toFloat() }
    }

    fun shareEmpty(layout: String): List<String> {
        val list = wheels.optJSONObject(layout)?.optJSONArray("share_empty") ?: return emptyList()
        return (0 until list.length()).map { list.getString(it) }
    }

    fun grid(name: String, level: Int): Grid? {
        val list = grids.optJSONArray("${name}_port_phone") ?: return null
        val single = list.length() == 1
        val index = if (single) 0 else (level - 1).coerceIn(0, list.length() - 1)
        val scale = if (single) latinScale(level) else 1f
        val g = list.getJSONObject(index)
        val slots = g.getJSONArray("slots")
        val out = ArrayList<Slot>(slots.length())
        for (i in 0 until slots.length()) {
            val s = slots.getJSONObject(i)
            out.add(
                Slot(
                    s.getString("slot"),
                    s.getDouble("x").toFloat(),
                    s.getDouble("y").toFloat() * scale,
                    s.getDouble("w").toFloat(),
                    s.getDouble("h").toFloat() * scale,
                ),
            )
        }
        return Grid(g.getDouble("height").toFloat() * scale, out)
    }

    private fun latinScale(level: Int): Float {
        val index = (level - 1).coerceIn(0, latinHeights.length() - 1)
        return latinHeights.getDouble(index).toFloat() / latinBase
    }

    private fun strings(o: JSONObject): Map<String, String> =
        o.keys().asSequence().associateWith { o.getString(it) }
}
