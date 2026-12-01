//! The style sheet of the select block.
//!
//! Pattern: none — only theme variables (constants, no behaviour).

/// CSS of the select block: only theme variables. The chosen row is told by the tick and the weight, not by colour alone; a
/// note (`unsupported`, `empty` without a way to create) has its own line under the control.
pub const STYLES: &str = r"
.fs-select { display: flex; flex-direction: column; gap: var(--space-1); }
.fs-select-trigger { display: flex; flex-direction: row; align-items: center; justify-content: space-between; gap: var(--space-2); width: 260px; padding: var(--space-1) var(--space-2); border-radius: var(--radius-default); border-width: 1px; border-color: var(--border); background: var(--surface); }
.fs-select-trigger:hover { background: var(--accent-subtle); }
.fs-select-value { color: var(--text-primary); font-size: var(--text-sm); }
.fs-select-none { color: var(--text-secondary); font-size: var(--text-sm); }
.fs-select-icon { color: var(--text-secondary); font-size: var(--text-sm); }
.fs-select-empty .fs-select-trigger { border-color: var(--border-focus); }
.fs-select-option { display: flex; flex-direction: row; align-items: center; gap: var(--space-2); padding: var(--space-1) var(--space-2); border-radius: var(--radius-default); border-width: 2px; border-color: transparent; cursor: pointer; }
.fs-select-option:hover { background: var(--accent-subtle); }
.fs-select-mark { color: var(--text-primary); font-size: var(--text-base); }
.fs-select-label { color: var(--text-primary); font-size: var(--text-sm); }
.fs-select-field { width: 260px; padding: var(--space-1) var(--space-2); border-radius: var(--radius-default); border-width: 1px; border-color: var(--border); background: var(--surface); }
.fs-select-note { color: var(--text-secondary); font-size: var(--text-sm); }
";
