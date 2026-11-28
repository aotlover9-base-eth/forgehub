import { useState } from 'react';
import { Link, useNavigate, useSearchParams } from 'react-router-dom';
import { Button, Callout, Card, Icon, IconButton, PageHeader, TextField, useToast } from '../design';
import { ApiError } from '../api/client';
import { m } from '../i18n/messages';
import { usePasswordResetConfirm } from '../api/hooks';
import { passwordIssue } from '../validation';

/**
 * Land here from the emailed link (?token=…). A successful
 * reset revokes every session and API token on the account
 * server-side, so the only way forward is a fresh login with
 * the new password.
 */
export default function ResetPasswordPage() {
  const [params] = useSearchParams();
  const token = params.get('token') ?? '';
  const [password, setPassword] = useState('');
  const [confirm, setConfirm] = useState('');
  const [showPassword, setShowPassword] = useState(false);
  const [formError, setFormError] = useState<string | null>(null);
  const reset = usePasswordResetConfirm();
  const navigate = useNavigate();
  const toast = useToast();

  if (!token) {
    return (
      <div className="fh-auth-wrap">
        <div className="fh-auth-brand">
          <Icon name="terminal" />
          <span>ForgeHub</span>
        </div>
        <PageHeader title={m.auth.resetMissingTitle} />
        <Card variant="outlined">
          <p style={{ margin: 0, color: 'var(--fh-text-2)' }}>
            {m.auth.resetMissingBefore}{' '}
            <Link to="/forgot-password">{m.auth.resetMissingLink}</Link>.
          </p>
        </Card>
      </div>
    );
  }

  const pwdIssue = passwordIssue(password, '');

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    setFormError(null);
    if (pwdIssue) {
      setFormError(pwdIssue);
      return;
    }
    if (password !== confirm) {
      setFormError(m.auth.resetMismatch);
      return;
    }
    reset.mutate(
      { token, new_password: password },
      {
        onSuccess: () => {
          toast({ message: m.auth.resetUpdatedToast });
          navigate('/login', { replace: true });
        },
        onError: (error) => {
          setFormError(
            error instanceof ApiError
              ? error.uiMessage
              : m.auth.resetFailed,
          );
        },
      },
    );
  };

  return (
    <div className="fh-auth-wrap">
      <div className="fh-auth-brand">
        <Icon name="terminal" />
        <span>ForgeHub</span>
      </div>
      <PageHeader
        title={m.auth.resetTitle}
        subtitle={m.auth.resetSubtitle}
      />
      <Card variant="outlined">
        <form onSubmit={submit} style={{ display: 'grid', gap: 'var(--fh-space-4)' }}>
          <div style={{ display: 'flex', gap: 'var(--fh-space-2)', alignItems: 'flex-start' }}>
            <div style={{ flex: 1 }}>
              <TextField
                label={m.auth.resetNewPassword}
                value={password}
                onChange={setPassword}
                errorText={pwdIssue ?? undefined}
                type={showPassword ? 'text' : 'password'}
                autoComplete="new-password"
                required
              />
            </div>
            <IconButton
              icon={showPassword ? 'visibility_off' : 'visibility'}
              label={showPassword ? m.common.hidePassword : m.common.showPassword}
              onClick={() => setShowPassword(!showPassword)}
            />
          </div>
          <TextField
            label={m.auth.resetConfirmPassword}
            value={confirm}
            onChange={setConfirm}
            type={showPassword ? 'text' : 'password'}
            autoComplete="new-password"
            required
          />
          {formError ? (
            <Callout tone="danger" title={formError} />
          ) : null}
          <Button
            variant="filled"
            type="submit"
            disabled={reset.isPending || !password || !confirm}
          >
            {reset.isPending ? m.auth.resetPending : m.auth.resetSubmit}
          </Button>
        </form>
      </Card>
      <p style={{ margin: 0, color: 'var(--fh-text-2)', fontSize: 'var(--md-sys-typescale-body-small-size)' }}>
        {m.auth.resetExpiredBefore} <Link to="/forgot-password">{m.auth.resetRequestNew}</Link>
      </p>
    </div>
  );
}
