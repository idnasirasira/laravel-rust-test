import Alpine from 'alpinejs'
import DOMPurify from 'dompurify'
import { marked } from 'marked'

marked.setOptions({ gfm: true, breaks: true })

/** Renders the Markdown preview. DOMPurify removes anything dangerous the parser let through. */
function renderPreview(source) {
    return DOMPurify.sanitize(marked.parse(source, { async: false }), {
        ALLOWED_URI_REGEXP: /^(?:https?:|mailto:|#)/i,
    })
}

Alpine.data('journalEditor', (initialBody = '') => ({
    body: initialBody,
    mode: 'write',

    init() {
        this.$nextTick(() => this.autoGrow())
    },

    get wordCount() {
        const trimmed = this.body.trim()
        return trimmed ? trimmed.split(/\s+/).length : 0
    },

    get readingMinutes() {
        return this.wordCount === 0 ? 0 : Math.ceil(this.wordCount / 200)
    },

    get previewHtml() {
        if (!this.body.trim()) return ''
        return renderPreview(this.body)
    },

    autoGrow() {
        const el = this.$refs.textarea
        if (!el) return
        el.style.height = 'auto'
        el.style.height = `${Math.max(el.scrollHeight, 340)}px`
    },

    wrap(before, after, fallback = '') {
        const el = this.$refs.textarea
        if (!el) return
        const start = el.selectionStart
        const end = el.selectionEnd
        const selected = this.body.slice(start, end) || fallback
        this.body = this.body.slice(0, start) + before + selected + after + this.body.slice(end)
        this.$nextTick(() => {
            el.focus()
            const cursorStart = start + before.length
            el.setSelectionRange(cursorStart, cursorStart + selected.length)
            this.autoGrow()
        })
    },

    prefixLine(prefix) {
        const el = this.$refs.textarea
        if (!el) return
        const start = el.selectionStart
        const lineStart = this.body.lastIndexOf('\n', start - 1) + 1
        this.body = this.body.slice(0, lineStart) + prefix + this.body.slice(lineStart)
        this.$nextTick(() => {
            el.focus()
            const pos = start + prefix.length
            el.setSelectionRange(pos, pos)
            this.autoGrow()
        })
    },

    handleKeydown(event) {
        if (!(event.metaKey || event.ctrlKey)) return
        const key = event.key.toLowerCase()
        if (key === 's') {
            event.preventDefault()
            this.$refs.form?.requestSubmit()
        } else if (key === 'b') {
            event.preventDefault()
            this.wrap('**', '**', 'teks')
        } else if (key === 'i') {
            event.preventDefault()
            this.wrap('*', '*', 'teks')
        }
    },
}))

window.Alpine = Alpine
Alpine.start()
