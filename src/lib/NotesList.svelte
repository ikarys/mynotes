<script lang="ts">
	import { tick } from 'svelte';
	import { workspace } from './workspace.svelte';
	import { sidebar } from './sidebar.svelte';
	import type { NoteMeta } from './api';
	import { relativeTime, groupNotes } from './text';
	import KindIcon from './KindIcon.svelte';
	import { confirmer } from './confirm.svelte';
	import ChevronsLeft from '@lucide/svelte/icons/chevrons-left';
	import Pin from '@lucide/svelte/icons/pin';
	import PinOff from '@lucide/svelte/icons/pin-off';
	import Lock from '@lucide/svelte/icons/lock-keyhole';
	import LockOpen from '@lucide/svelte/icons/lock-keyhole-open';
	import Trash2 from '@lucide/svelte/icons/trash-2';
	import FolderInput from '@lucide/svelte/icons/folder-input';
	import Plus from '@lucide/svelte/icons/plus';

	const LIMIT = 200;

	const shown = $derived(workspace.notes.slice(0, LIMIT));

	const groups = $derived(groupNotes(shown));

	const sectionNames = $derived(
		[...new Set(workspace.notes.map((meta) => meta.section).filter((name) => name !== null))].sort()
	);

	let editingId = $state<number | null>(null);
	let editingField = $state<'title' | 'section'>('title');

	function edit(id: number, field: 'title' | 'section') {
		editingId = id;
		editingField = field;
	}

	function newNoteOnEmptySpace(event: MouseEvent) {
		if ((event.target as Element).closest('li, header, footer')) return;
		void workspace.newNote('doc');
	}

	function focusSelect(node: HTMLInputElement) {
		node.focus();
		node.select();
	}

	async function finishRename(meta: NoteMeta, value: string | null, refocus: boolean) {
		if (editingId !== meta.id) return;
		editingId = null;
		if (value !== null && editingField === 'section') {
			if (value.trim() !== (meta.section ?? '')) await workspace.moveToSection(meta.id, value);
		} else if (value !== null && value.trim() !== meta.title) {
			await workspace.rename(meta.id, value);
		}
		if (refocus) {
			await tick();
			document.querySelector<HTMLElement>(`[data-note-id="${meta.id}"]`)?.focus();
		}
	}

	function renameKeys(event: KeyboardEvent, meta: NoteMeta) {
		const input = event.currentTarget as HTMLInputElement;
		if (event.key === 'Enter') void finishRename(meta, input.value, true);
		else if (event.key === 'Escape') {
			event.stopPropagation();
			void finishRename(meta, null, true);
		}
	}

	async function trash(meta: NoteMeta) {
		const title = meta.title || 'Untitled';
		const ok = await confirmer.ask(
			'Move to trash?',
			`"${title}" goes to the trash. You can restore it for 30 days.`,
			'Move to trash'
		);
		if (ok) await workspace.trash(meta.id);
	}

	const countText = $derived(
		workspace.notes.length > LIMIT
			? `Latest ${LIMIT} of ${workspace.notes.length} notes`
			: `${workspace.notes.length} ${workspace.notes.length === 1 ? 'note' : 'notes'}`
	);
</script>

{#if sidebar.open}
	<!-- svelte-ignore a11y_no_noninteractive_element_interactions -- double-click is a mouse shortcut; the + button and Ctrl+N cover the keyboard. -->
	<aside class="notes" aria-label="Notes" ondblclick={newNoteOnEmptySpace}>
		<header class="notes-head">
			<span class="notes-head-label">Notes</span>
			<button class="tool" title="New note (Ctrl+N)" aria-label="New note" onclick={() => void workspace.newNote('doc')}>
				<Plus size={16} />
			</button>
		</header>
		{#if workspace.notes.length === 0}
			<p class="notes-empty">No notes yet</p>
		{:else}
			<div class="notes-scroll">
				{#each groups as group (group.key)}
					<h2 class="notes-group">{group.label}</h2>
					<ul class="notes-items" role="list">
						{#each group.items as meta (meta.id)}
							<li>
								{#if editingId === meta.id}
									<div class="note editing" class:active={meta.id === workspace.activeId}>
										<span class="note-top">
											<KindIcon kind={meta.kind} size={14} />
											<input
												class="note-rename"
												aria-label={editingField === 'section' ? 'Section' : 'Note title'}
												placeholder={editingField === 'section' ? 'No section' : 'Automatic title'}
												maxlength={editingField === 'section' ? 60 : 200}
												list={editingField === 'section' ? 'note-sections' : undefined}
												value={editingField === 'section' ? (meta.section ?? '') : meta.title}
												use:focusSelect
												onkeydown={(event) => renameKeys(event, meta)}
												onblur={(event) => void finishRename(meta, event.currentTarget.value, false)}
											/>
										</span>
									</div>
								{:else}
									<button
										class="note"
										class:active={meta.id === workspace.activeId}
										aria-current={meta.id === workspace.activeId ? 'true' : undefined}
										aria-keyshortcuts="F2"
										data-note-id={meta.id}
										onclick={() => workspace.open(meta)}
										ondblclick={() => edit(meta.id, 'title')}
										onkeydown={(event) => {
											if (event.key === 'F2') edit(meta.id, 'title');
										}}
									>
										<span class="note-top">
											<KindIcon kind={meta.kind} size={14} />
											<span class="note-title" class:untitled={!meta.title}>
												{meta.title ? meta.title : 'Untitled'}
											</span>
											{#if meta.locked}
												<span class="note-flag" role="img" aria-label="Locked" title="Locked">
													<Lock size={14} />
												</span>
											{/if}
											<span class="note-time">{relativeTime(meta.updated_at)}</span>
										</span>
									</button>
									<span class="note-actions">
										<button
											class="note-action"
											aria-label="Move to section"
											title={meta.section ? `Section: ${meta.section}` : 'Move to section'}
											onclick={() => edit(meta.id, 'section')}
										>
											<FolderInput size={14} />
										</button>
										<button
											class="note-action"
											aria-label={meta.pinned ? 'Unpin' : 'Pin to top'}
											title={meta.pinned ? 'Unpin' : 'Pin to top'}
											onclick={() => workspace.pin(meta.id, !meta.pinned)}
										>
											{#if meta.pinned}<PinOff size={14} />{:else}<Pin size={14} />{/if}
										</button>
										<button
											class="note-action"
											aria-label={meta.locked ? 'Unlock' : 'Lock against deletion'}
											title={meta.locked ? 'Unlock' : 'Lock against deletion'}
											onclick={() => workspace.lock(meta.id, !meta.locked)}
										>
											{#if meta.locked}<LockOpen size={14} />{:else}<Lock size={14} />{/if}
										</button>
										<button
											class="note-action danger"
											aria-label="Move to trash"
											title={meta.locked ? 'Unlock to move to trash' : 'Move to trash'}
											disabled={meta.locked}
											onclick={() => void trash(meta)}
										>
											<Trash2 size={14} />
										</button>
									</span>
								{/if}
							</li>
						{/each}
					</ul>
				{/each}
			</div>
		{/if}
		<datalist id="note-sections">
			{#each sectionNames as name (name)}
				<option value={name}></option>
			{/each}
		</datalist>
		<footer class="notes-foot">
			<span class="notes-count">{countText}</span>
			<button class="tool" title="Hide notes list" aria-label="Hide notes list" onclick={() => sidebar.toggle()}>
				<ChevronsLeft size={16} />
			</button>
		</footer>
	</aside>
{/if}
