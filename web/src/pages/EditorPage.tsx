import { useEffect, useMemo, useRef, useState } from 'react';
import { fmt, m } from '../i18n/messages';
import { useBlocker, useNavigate, useParams } from 'react-router-dom';
import {
  Button,
  Callout,
  Card,
  Chip,
  ConfirmDialog,
  ErrorState,
  IconButton,
  PageHeader,
  SegmentedControl,
  Skeleton,
  Switch,
  Tabs,
  TextField,
  TrustBadge,
  useToast,
} from '../design';
import { ApiError } from '../api/client';
import {
  useCreateSnippet,
  useMe,
  useNameAvailability,
  usePatchSnippet,
  useSnippet,
  useUpdateSnippet,
  useValidate,
} from '../api/hooks';
import type { Snippet, ValidationResult, Visibility } from '../api/types';
import { snippetNameIssue, tagIssue } from '../validation';

const MAX_BODY_BYTES = 65536;
const VISIBILITY_HELP: { id: Visibility; label: string; help: string }[] = [
  { id: 'private', label: m.design.visibilityPrivate, help: m.editor.helpPrivate },
  { id: 'unlisted', label: m.design.visibilityUnlisted, help: m.editor.helpUnlisted },
  { id: 'public', label: m.design.visibilityPublic, help: m.editor.helpPublic },
];

type Mode = 'script' | 'steps';

type InitialValues = {
  name: string;
  description: string;
  visibility: Visibility;
  tags: string[];
  body: string;
  mode: Mode;
};

/** Route wrapper: in edit mode, fetch the snippet first; the
 * form itself is a separate component so its state can be
 * initialised from props (no set-state-in-effect). */
export default function EditorPage() {
  const params = useParams<{ owner: string; name: string }>();
  const editing = params.owner !== undefined && params.name !== undefined;
  const existing = useSnippet(params.owner ?? '', params.name ?? '', editing);
  const navigate = useNavigate();

  if (!editing) {
    return (
      <EditorForm
        initial={{ name: '', description: '', visibility: 'private', tags: [], body: '', mode: 'script' }}
      />
    );
  }
  if (existing.isPending) {
    return (
      <Card variant="outlined">
        <Skeleton lines={5} />
      </Card>
    );
  }
  if (existing.isError || !existing.data) {
    return (
      <ErrorState
        title={m.editor.notFoundTitle}
        message={m.editor.notFoundMessage}
        retryLabel="Back to dashboard"
        onRetry={() => navigate('/dashboard')}
      />
    );
  }
  const s = existing.data;
  return (
    <EditorForm
      existing={s}
      initial={{
        name: s.name,
        description: s.description,
        visibility: s.visibility,
        tags: s.tags,
        body: s.body,
        mode: s.summary?.mode ?? 'script',
      }}
    />
  );
}

function EditorForm({ initial, existing }: { initial: InitialValues; existing?: Snippet }) {
  const editing = existing !== undefined;
  const me = useMe();
  const navigate = useNavigate();
  const toast = useToast();

  const [name, setName] = useState(initial.name);
  const [description, setDescription] = useState(initial.description);
  const [visibility, setVisibility] = useState<Visibility>(initial.visibility);
  const [tags, setTags] = useState<string[]>(initial.tags);
  const [tagDraft, setTagDraft] = useState('');
  const [mode, setMode] = useState<Mode>(initial.mode);
  const [body, setBody] = useState(initial.body);
  const [message, setMessage] = useState('');
  const [wrap, setWrap] = useState(false);
  const [showLines, setShowLines] = useState(true);
  const [validation, setValidation] = useState<ValidationResult | null>(null);
  const [validating, setValidating] = useState(false);
  const [conflict, setConflict] = useState(false);
  const [justSaved, setJustSaved] = useState(false);
  const escArmed = useRef(false);
  const gutterRef = useRef<HTMLDivElement>(null);
  const bodyRef = useRef<HTMLTextAreaElement>(null);

  const [base, setBase] = useState(initial);
  const dirty = useMemo(() => {
    if (!editing) return name !== '' || body !== '' || description !== '' || tags.length > 0;
    return (
      description !== base.description ||
      visibility !== base.visibility ||
      body !== base.body ||
      JSON.stringify(tags) !== JSON.stringify(base.tags)
    );
  }, [editing, name, body, description, tags, visibility, base]);

  // After a successful save we navigate away ourselves; the
  // guard must stand down for that one navigation or it would
  // block the post-save redirect as if it were a discard. The
  // blocker is a function so it reads this ref at navigation
  // time (a state flag would race the blocker's own update).
  const allowLeave = useRef(false);
  const saveTimerRef = useRef<number | null>(null);
  useEffect(() => {
    return () => {
      if (saveTimerRef.current !== null) window.clearTimeout(saveTimerRef.current);
    };
  }, []);
  const navigateAfterSave = (path: string) => {
    allowLeave.current = true;
    navigate(path, { replace: true });
  };
  /** Save success: flash the inline check on the save
   * button for a beat, then leave (A6). */
  const succeedSave = (path: string) => {
    allowLeave.current = true;
    setJustSaved(true);
    setBase({ name, description, visibility, tags, body, mode });
    if (saveTimerRef.current !== null) window.clearTimeout(saveTimerRef.current);
    saveTimerRef.current = window.setTimeout(() => navigateAfterSave(path), 500);
  };

  // Unsaved-changes guard: router navigation + tab close.
  const blocker = useBlocker(() => dirty && !allowLeave.current);
  useEffect(() => {
    if (!dirty) return;
    const onBeforeUnload = (e: BeforeUnloadEvent) => e.preventDefault();
    window.addEventListener('beforeunload', onBeforeUnload);
    return () => window.removeEventListener('beforeunload', onBeforeUnload);
  }, [dirty]);

  // Debounced server validation (the live panel).
  const validate = useValidate();
  const validateMutate = validate.mutate;
  const emptyNewDraft = !editing && name === '' && body === '';
  useEffect(() => {
    if (emptyNewDraft) return;
    const timer = window.setTimeout(() => {
      setValidating(true);
      validateMutate(
        { name: name || 'untitled-snippet', body, mode },
        {
          onSuccess: (result) => {
            setValidation(result);
            setValidating(false);
          },
          onError: () => setValidating(false),
        },
      );
    }, 500);
    return () => window.clearTimeout(timer);
  }, [emptyNewDraft, name, body, mode, validateMutate]);

  // Debounced name availability (new snippets only).
  const [debouncedName, setDebouncedName] = useState('');
  useEffect(() => {
    const timer = window.setTimeout(() => setDebouncedName(name), 400);
    return () => window.clearTimeout(timer);
  }, [name]);
  const availability = useNameAvailability(me.data?.username, debouncedName, !editing);

  const activeValidation = emptyNewDraft ? null : validation;
  const activeValidating = emptyNewDraft ? false : validating;
  const bodyBytes = useMemo(() => new TextEncoder().encode(body).length, [body]);
  const overSize = bodyBytes > MAX_BODY_BYTES;
  const nameIssue = snippetNameIssue(name);
  const secrets = activeValidation?.secret_findings ?? [];
  const saveBlocked =
    name.length === 0 ||
    !!nameIssue ||
    (!editing && availability.data === 'taken') ||
    overSize ||
    secrets.length > 0 ||
    activeValidation?.valid === false ||
    body.trim() === '';

  const create = useCreateSnippet();
  const update = useUpdateSnippet();
  const patch = usePatchSnippet();

  const onSaveError = (error: ApiError) => {
    if (error.status === 412) {
      setConflict(true);
    } else if (error.status === 422) {
      toast({ message: m.editor.secretsToast });
    } else if (error.code === 'name_taken') {
      toast({ message: m.editor.nameTakenToast });
    } else {
      toast({ message: error.uiMessage });
    }
  };

  const save = () => {
    const input = {
      name,
      description: description || undefined,
      visibility,
      tags,
      mode,
      body,
      message: message || undefined,
    };
    if (!editing) {
      create.mutate(input, {
        onSuccess: (snippet) => {
          toast({ message: fmt(m.editor.savedToast, { name: snippet.name }) });
          succeedSave(`/${snippet.owner}/${snippet.name}`);
        },
        onError: onSaveError,
      });
      return;
    }
    const s = existing;
    const metaChanged =
      description !== s.description || visibility !== s.visibility || JSON.stringify(tags) !== JSON.stringify(s.tags);
    const visibilityChanged = visibility !== s.visibility;
    const bodyChanged = body !== s.body;
    if (!bodyChanged) {
      if (metaChanged) {
        patch.mutate(
          { owner: s.owner, name: s.name, patch: { description, visibility, tags } },
          {
            onSuccess: () => {
              toast({ message: m.editor.savedPlain });
              succeedSave(`/${s.owner}/${s.name}`);
            },
            onError: onSaveError,
          },
        );
      } else {
        toast({ message: m.editor.savedPlain });
        succeedSave(`/${s.owner}/${s.name}`);
      }
      return;
    }
    update.mutate(
      { owner: s.owner, name: s.name, ifMatch: s.version, input },
      {
        onSuccess: (saved) => {
          if (visibilityChanged) {
            patch.mutate(
              { owner: saved.owner, name: saved.name, patch: { visibility } },
              {
                onSuccess: () => {
                  toast({ message: fmt(m.editor.savedVersion, { version: saved.version }) });
                  succeedSave(`/${saved.owner}/${saved.name}`);
                },
                onError: onSaveError,
              },
            );
          } else {
            toast({ message: fmt(m.editor.savedVersion, { version: saved.version }) });
            succeedSave(`/${saved.owner}/${saved.name}`);
          }
        },
        onError: onSaveError,
      },
    );
  };

  const overwriteConflict = () => {
    setConflict(false);
    if (!existing) return;
    // Re-fetch to learn the latest version, then retry the
    // PUT against it with the user's text.
    void fetchLatest(existing).then((fresh) => {
      if (!fresh) return;
      update.mutate(
        {
          owner: fresh.owner,
          name: fresh.name,
          ifMatch: fresh.version,
          input: { name, description, visibility, tags, mode, body, message: message || undefined },
        },
        {
          onSuccess: (saved) => {
            toast({ message: fmt(m.editor.savedVersion, { version: saved.version }) });
            succeedSave(`/${saved.owner}/${saved.name}`);
          },
          onError: onSaveError,
        },
      );
    });
  };

  /** Conflict resolution: take the server's latest version
   * into the form (fields and dirty-base both reset). */
  const reloadTheirs = () => {
    if (!existing) return;
    void fetchLatest(existing).then((fresh) => {
      if (!fresh) {
        toast({ message: m.editor.loadLatestFailed });
        return;
      }
      const freshInitial = {
        name: fresh.name,
        description: fresh.description,
        visibility: fresh.visibility,
        tags: fresh.tags,
        body: fresh.body,
        mode: fresh.summary?.mode ?? ('script' as Mode),
      };
      setBase(freshInitial);
      setDescription(fresh.description);
      setVisibility(fresh.visibility);
      setTags(fresh.tags);
      setBody(fresh.body);
      setMode(freshInitial.mode);
      setMessage('');
      setConflict(false);
      toast({ message: fmt(m.editor.loadedVersion, { version: fresh.version }) });
    });
  };

  // Ctrl+S / Cmd+S saves from anywhere in the form.
  const saveRef = useRef<() => void>(() => {});
  // Latest-ref pattern: the ref is refreshed in an
  // effect (refs are never written during render), so
  // the stable key handler below always calls the
  // current save closure.
  useEffect(() => {
    saveRef.current = save;
  });
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
        e.preventDefault();
        saveRef.current();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  const addTag = () => {
    const t = tagDraft.trim().toLowerCase();
    if (!t) return;
    const issue = tagIssue(t);
    if (issue) {
      toast({ message: issue });
      return;
    }
    if (tags.includes(t)) {
      setTagDraft('');
      return;
    }
    if (tags.length >= 20) {
      toast({ message: m.editor.tooManyTags });
      return;
    }
    setTags([...tags, t]);
    setTagDraft('');
  };

  const onBodyKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === 'Escape') {
      escArmed.current = true;
      return;
    }
    if (e.key === 'Tab') {
      if (escArmed.current) {
        // Esc, then Tab leaves the editor (no keyboard trap).
        escArmed.current = false;
        return;
      }
      e.preventDefault();
      const el = e.currentTarget;
      const start = el.selectionStart;
      el.setRangeText('  ', start, el.selectionEnd, 'end');
      setBody(el.value);
    } else {
      escArmed.current = false;
    }
  };

  const jumpToLine = (lineNum: number) => {
    const el = bodyRef.current;
    if (!el) return;
    const lines = body.split('\n');
    const idx = Math.max(0, Math.min(lines.length - 1, lineNum - 1));
    let offset = 0;
    for (let i = 0; i < idx; i += 1) offset += lines[i].length + 1;
    el.focus();
    el.setSelectionRange(offset, offset + lines[idx].length);
  };

  const hashPreview = activeValidation?.hash ? activeValidation.hash.slice(0, 8) : null;

  const panel = (
    <Card variant="outlined">
      <div className="fh-card-head">
        <h2 className="fh-card-head__title">{m.editor.checks}</h2>
        {secrets.length > 0 ? (
          <TrustBadge tone="danger" label={m.design.trustSecretBlocked} />
        ) : activeValidation?.valid && hashPreview ? (
          <TrustBadge tone="verified" label={`sha256:${hashPreview}`} title={activeValidation.hash} mono />
        ) : null}
      </div>

      <div style={{ display: 'grid', gap: 'var(--fh-space-3)' }}>
        {activeValidating && !activeValidation ? (
          <p style={{ margin: 0, color: 'var(--fh-text-2)' }}>{m.editor.checking}</p>
        ) : null}

        {secrets.length > 0 ? (
          <Callout tone="danger" title={m.editor.secretsFound}>
            <ul style={{ margin: 0, paddingInlineStart: 'var(--fh-space-4)' }}>
              {secrets.map((f, i) => (
                <li key={i}>{fmt(m.editor.secretLine, { line: f.line, kind: f.kind.replace(/_/g, ' ') })}</li>
              ))}
            </ul>
          </Callout>
        ) : null}

        {activeValidation && !activeValidation.valid && secrets.length === 0 ? (
          <Callout tone="danger" title={m.editor.problemsTitle}>
            <ul style={{ margin: 0, paddingInlineStart: 'var(--fh-space-4)' }}>
              {activeValidation.errors.map((err, i) => (
                <li key={i}>
                  {err.line ? fmt(m.editor.errorLine, { line: err.line }) : ''}
                  {err.message}
                </li>
              ))}
            </ul>
          </Callout>
        ) : null}

        {activeValidation?.valid ? (
          <Callout tone="verified" title={m.editor.validReady} />
        ) : null}

        {activeValidation?.summary && activeValidation.summary.lint_warnings.length > 0 ? (
          <Callout tone="warn" title={m.editor.warningsTitle}>
            <ul style={{ margin: 0, paddingInlineStart: 'var(--fh-space-4)' }}>
              {activeValidation.summary.lint_warnings.map((w, i) => (
                <li key={i}>
                  <button
                    type="button"
                    onClick={() => jumpToLine(w.line)}
                    aria-label={fmt(m.editor.jumpToLine, { line: w.line })}
                    style={{
                      background: 'none',
                      border: 'none',
                      padding: 0,
                      color: 'inherit',
                      font: 'inherit',
                      cursor: 'pointer',
                      textDecoration: 'underline',
                    }}
                  >
                    {fmt(m.editor.lintLine, { line: w.line, message: w.message })}
                  </button>
                </li>
              ))}
            </ul>
          </Callout>
        ) : null}

        {activeValidation?.summary ? (
          <ul style={{ margin: 0, paddingInlineStart: 'var(--fh-space-4)', color: 'var(--fh-text-2)' }}>
            <li className="fh-mono">
              {activeValidation.summary.mode === 'steps'
                ? fmt(m.editor.stepsCount, { count: activeValidation.summary.steps_count })
                : fmt(m.editor.linesCount, { count: body.split('\n').length })}
            </li>
            <li className="fh-mono">
              {fmt(m.editor.sizeLine, { size: bodyBytes.toLocaleString(), max: MAX_BODY_BYTES.toLocaleString() })}
              {overSize ? m.editor.tooLargeSuffix : ''}
            </li>
            {activeValidation.summary.uses_sudo ? <li>{m.editor.usesSudo}</li> : null}
            {activeValidation.summary.variables.length > 0 ? (
              <li style={{ display: 'flex', gap: 'var(--fh-space-1)', flexWrap: 'wrap', alignItems: 'center' }}>
                <span>{m.editor.variablesLabel}</span>
                {activeValidation.summary.variables.map((v) => (
                  <Chip key={v} label={v} />
                ))}
              </li>
            ) : null}
          </ul>
        ) : null}

        {activeValidation?.summary?.parameters && activeValidation.summary.parameters.length > 0 ? (
          <div>
            <p style={{ fontWeight: 600, margin: '0 0 var(--fh-space-1)' }}>{m.editor.parametersTitle}</p>
            <ul style={{ margin: 0, paddingInlineStart: 'var(--fh-space-4)', color: 'var(--fh-text-2)' }}>
              {activeValidation.summary.parameters.map((p) => (
                <li key={p.name}>
                  <code>{p.name}</code> <Chip label={p.type} />
                  {p.required ? m.editor.paramRequired : ''}
                  {p.choices ? fmt(m.editor.paramOneOf, { choices: p.choices.join(', ') }) : ''}
                  {p.default !== undefined ? fmt(m.editor.paramDefault, { value: p.default }) : ''}
                  {p.type === 'secret' ? m.editor.paramSecretNote : ''}
                  {p.description ? fmt(m.editor.paramDescription, { description: p.description }) : ''}
                </li>
              ))}
            </ul>
            <p style={{ color: 'var(--fh-text-3)', fontSize: 'var(--md-sys-typescale-body-small-size)', marginBottom: 0 }}>
              {m.editor.typesNoteBefore} <code>variables:</code> {m.editor.typesNoteMiddle}{' '}<code>type:</code> {m.editor.typesNoteAfter}
            </p>
          </div>
        ) : null}

        {editing ? (
          <TextField label={m.editor.versionMessageLabel} value={message} onChange={setMessage} maxLength={200} />
        ) : null}

        <div style={{ display: 'flex', gap: 'var(--fh-space-2)', flexWrap: 'wrap' }}>
          <Button
            variant="filled"
            icon={justSaved ? 'check' : undefined}
            onClick={save}
            disabled={justSaved || saveBlocked || create.isPending || update.isPending || patch.isPending}
          >
            {justSaved ? m.editor.savedButton : editing ? m.editor.saveNewVersion : m.editor.saveSnippet}
          </Button>
          <Button variant="text" onClick={() => navigate(-1)}>
            {m.editor.cancel}
          </Button>
        </div>

        <p style={{ margin: 0, color: 'var(--fh-text-3)', fontSize: 'var(--md-sys-typescale-body-small-size)' }}>
          {m.editor.tabHint}
        </p>
      </div>
    </Card>
  );

  const metaHeader = (
    <div className="fh-editor-meta">
      <div className="fh-editor-meta__row">
        <TextField
          label={m.editor.nameLabel}
          value={name}
          onChange={setName}
          readOnly={editing}
          errorText={
            nameIssue ??
            (!editing && availability.data === 'taken' ? m.editor.nameTaken : undefined)
          }
          supportingText={
            editing
              ? m.editor.nameLockedHint
              : !editing && availability.data === 'free'
                ? m.editor.nameAvailable
                : m.editor.nameHint
          }
        />
        <TextField label={m.editor.descriptionLabel} value={description} onChange={setDescription} maxLength={280} supportingText={m.editor.descriptionHint} />
      </div>

      <div className="fh-editor-meta__row">
        <div>
          <SegmentedControl
            ariaLabel={m.editor.visibilityAria}
            options={VISIBILITY_HELP.map((v) => ({ id: v.id, label: v.label }))}
            value={visibility}
            onChange={setVisibility}
          />
          <p style={{ color: 'var(--fh-text-3)', fontSize: 'var(--md-sys-typescale-body-small-size)', margin: 'var(--fh-space-1) 0 0' }}>
            {VISIBILITY_HELP.find((v) => v.id === visibility)?.help}
          </p>
        </div>
        <div>
          <div style={{ display: 'flex', gap: 'var(--fh-space-2)', alignItems: 'flex-start' }}>
            <div style={{ flex: 1 }}>
              <TextField label={m.editor.addTagLabel} value={tagDraft} onChange={setTagDraft} supportingText={fmt(m.editor.tagsCount, { count: tags.length })} />
            </div>
            <Button variant="tonal" onClick={addTag}>
              {m.editor.add}
            </Button>
          </div>
          {tags.length > 0 ? (
            <div className="fh-row-meta" style={{ marginTop: 'var(--fh-space-2)' }}>
              {tags.map((tag) => (
                <span key={tag} style={{ display: 'inline-flex', alignItems: 'center', gap: 'var(--fh-space-1)' }}>
                  <Chip label={tag} />
                  <IconButton icon="close" label={fmt(m.editor.removeTag, { tag })} onClick={() => setTags(tags.filter((t) => t !== tag))} />
                </span>
              ))}
            </div>
          ) : null}
        </div>
      </div>
    </div>
  );

  const codePane = (
    <Card variant="outlined">
      <div style={{ display: 'grid', gap: 'var(--fh-space-3)' }}>
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: 'var(--fh-space-2)' }}>
          <Tabs
            ariaLabel={m.editor.bodyModeAria}
            tabs={[
              { id: 'script', label: m.editor.tabScript },
              { id: 'steps', label: m.editor.tabSteps },
            ]}
            activeIndex={mode === 'script' ? 0 : 1}
            onChange={(i) => setMode(i === 0 ? 'script' : 'steps')}
          />
          <div style={{ display: 'flex', gap: 'var(--fh-space-3)', alignItems: 'center', flexWrap: 'wrap' }}>
            <Switch checked={wrap} onChange={setWrap} label={m.editor.softWrap} />
            <Switch checked={showLines} onChange={setShowLines} label={m.editor.lineNumbers} />
          </div>
        </div>
        <div className="fh-editor-code-surface" style={{ display: 'flex', padding: 0, overflow: 'hidden' }}>
          {showLines ? (
            <div
              ref={gutterRef}
              aria-hidden="true"
              className="fh-editor-textarea"
              style={{
                padding: 'var(--fh-space-3) var(--fh-space-2)',
                textAlign: 'end',
                color: 'var(--fh-text-3)',
                borderInlineEnd: '1px solid var(--fh-line-subtle)',
                overflow: 'hidden',
                userSelect: 'none',
                minWidth: '3ch',
              }}
            >
              {body.split('\n').map((_, i) => (
                <div key={i}>{i + 1}</div>
              ))}
            </div>
          ) : null}
          <textarea
            ref={bodyRef}
            className="fh-editor-textarea"
            aria-label={mode === 'script' ? m.editor.scriptBodyAria : m.editor.yamlBodyAria}
            value={body}
            onChange={(e) => setBody(e.target.value)}
            onKeyDown={onBodyKeyDown}
            onScroll={(e) => {
              if (gutterRef.current) gutterRef.current.scrollTop = e.currentTarget.scrollTop;
            }}
            placeholder={mode === 'script' ? 'sudo apt-get update\nsudo apt-get install -y curl git' : 'name: my-snippet\nsteps:\n  - run: echo hello'}
            rows={16}
            wrap={wrap && !showLines ? 'soft' : 'off'}
            style={{
              flex: 1,
              border: 'none',
              background: 'none',
              color: 'var(--fh-text)',
              padding: 'var(--fh-space-3)',
              resize: 'vertical',
              overflowX: showLines || !wrap ? 'auto' : 'hidden',
              whiteSpace: wrap && !showLines ? 'pre-wrap' : 'pre',
            }}
          />
        </div>
      </div>
    </Card>
  );

  return (
    <div>
      <PageHeader
        title={editing ? fmt(m.editor.editTitle, { name: initial.name }) : m.editor.newTitle}
        subtitle={editing ? m.editor.editSubtitle : m.editor.newSubtitle}
      />
      {metaHeader}
      <div className="fh-editor-split">
        <div>{codePane}</div>
        <aside className="fh-editor-inspector" aria-label={m.editor.inspectorSummary}>
          {panel}
        </aside>
      </div>

      <ConfirmDialog
        open={blocker.state === 'blocked'}
        headline={m.editor.discardHeadline}
        content={m.editor.discardContent}
        confirmLabel={m.editor.discardConfirm}
        cancelLabel={m.editor.keepEditing}
        danger
        onConfirm={() => blocker.proceed?.()}
        onCancel={() => blocker.reset?.()}
      />
      <md-dialog open={conflict || undefined} onClose={() => setConflict(false)}>
        <div slot="headline">{m.editor.conflictHeadline}</div>
        <div slot="content">
          {m.editor.conflictBody}
        </div>
        <div slot="actions" style={{ display: 'flex', gap: 'var(--fh-space-2)', flexWrap: 'wrap' }}>
          <Button variant="text" onClick={reloadTheirs}>
            {m.editor.reloadTheirs}
          </Button>
          <Button variant="text" onClick={() => setConflict(false)}>
            {m.editor.keepEditing}
          </Button>
          <Button variant="filled" onClick={overwriteConflict}>
            {m.editor.saveMine}
          </Button>
        </div>
      </md-dialog>
    </div>
  );
}

/** Plain fetch of the latest snippet for the conflict retry
 * (goes through the same client so CSRF/auth rules apply). */
async function fetchLatest(existing: Snippet): Promise<Snippet | null> {
  const { api } = await import('../api/client');
  try {
    return await api<Snippet>(
      `/snippets/${encodeURIComponent(existing.owner)}/${encodeURIComponent(existing.name)}`,
    );
  } catch {
    return null;
  }
}
