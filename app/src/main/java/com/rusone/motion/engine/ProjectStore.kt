package com.rusone.motion.engine

import java.io.File

/** Stores projects as Alight Motion-compatible `.xml` scene files in app storage. */
class ProjectStore(private val dir: File) {

    data class ProjectEntry(val name: String, val file: File, val modified: Long)

    init {
        if (!dir.exists()) dir.mkdirs()
    }

    fun list(): List<ProjectEntry> =
        dir.listFiles { f -> f.isFile && f.name.endsWith(".xml") }
            ?.map { ProjectEntry(it.nameWithoutExtension, it, it.lastModified()) }
            ?.sortedByDescending { it.modified }
            ?: emptyList()

    /** Save [xml] under [name]; the file name is sanitised and written atomically. */
    fun save(name: String, xml: String): File {
        val safe = sanitize(name)
        val target = File(dir, "$safe.xml")
        val tmp = File(dir, "$safe.xml.tmp")
        tmp.writeText(xml, Charsets.UTF_8)
        if (target.exists()) target.delete()
        if (!tmp.renameTo(target)) {
            target.writeText(xml, Charsets.UTF_8)
            tmp.delete()
        }
        return target
    }

    fun load(file: File): String = file.readText(Charsets.UTF_8)

    fun delete(file: File): Boolean = file.delete()

    fun rename(file: File, newName: String): File {
        val safe = sanitize(newName)
        val target = File(dir, "$safe.xml")
        if (target == file) return file
        val tmp = File(dir, "$safe.xml.tmp")
        tmp.writeText(load(file), Charsets.UTF_8)
        if (target.exists()) target.delete()
        tmp.renameTo(target)
        file.delete()
        return target
    }

    private fun sanitize(name: String): String {
        val cleaned = name.trim().map { c -> if (c.isLetterOrDigit() || c == ' ' || c == '_' || c == '-') c else '_' }.joinToString("")
        return cleaned.ifBlank { "Project" }.take(64)
    }
}
