import { Link, useNavigate, useParams } from 'react-router-dom';
import { fmt, m } from '../i18n/messages';
import { Card, CommandBar, EmptyState, Skeleton, StatusChip } from '../design';
import { useProfile, useProfileSnippets } from '../api/hooks';
import { relativeTime } from '../validation';

/**
 * A public profile: display name, bio, join date and public
 * snippets. The API never returns an email here, and neither
 * does this page.
 */
export default function ProfilePage() {
  const { username = '' } = useParams<{ username: string }>();
  const profile = useProfile(username);
  const snippets = useProfileSnippets(username);
  const navigate = useNavigate();

  if (profile.isPending) {
    return (
      <Card variant="outlined">
        <Skeleton lines={4} />
      </Card>
    );
  }
  if (profile.isError || !profile.data) {
    return (
      <EmptyState
        icon="person"
        titleLevel={1}
        title={m.profile.noSuchUser}
        message={m.profile.noSuchUserMessage}
        actionLabel="Go to Explore"
        onAction={() => navigate('/explore')}
      />
    );
  }
  const p = profile.data;
  return (
    <div className="fh-settings-container" style={{ display: 'grid', gap: 'var(--fh-space-4)' }}>
      <Card variant="outlined">
        <div style={{ display: 'flex', gap: 'var(--fh-space-4)', alignItems: 'flex-start', flexWrap: 'wrap' }}>
          <span
            className="fh-avatar fh-mono"
            aria-hidden="true"
          >
            {p.username.charAt(0).toUpperCase()}
          </span>
          <div style={{ flex: 1, minWidth: 200 }}>
            <h1 style={{ margin: 0, fontSize: 'var(--md-sys-typescale-headline-medium-size)', fontWeight: 500 }}>
              {p.display_name || p.username}
            </h1>
            <p style={{ margin: 'var(--fh-space-1) 0', color: 'var(--fh-text-2)', fontSize: 'var(--md-sys-typescale-body-small-size)' }}>
              @{p.username} · joined{' '}
              {new Date(p.created_at).toLocaleDateString(undefined, { year: 'numeric', month: 'long' })} ·{' '}
              <span className="fh-mono">
                {p.public_snippet_count} public snippet{p.public_snippet_count === 1 ? '' : 's'}
              </span>
            </p>
            {p.bio ? <p style={{ margin: 'var(--fh-space-2) 0 0', color: 'var(--fh-text)' }}>{p.bio}</p> : null}
          </div>
        </div>
      </Card>

      <h2 style={{ margin: 0, fontSize: 'var(--md-sys-typescale-title-medium-size)' }}>{m.profile.publicSnippets}</h2>
      {snippets.isPending ? (
        <Skeleton lines={3} />
      ) : snippets.data && snippets.data.snippets.length > 0 ? (
        <div className="fh-explore-grid fh-list-enter">
          {snippets.data.snippets.map((s) => (
            <Card key={s.name} variant="outlined">
              <div style={{ display: 'grid', gap: 'var(--fh-space-2)' }}>
                <div className="fh-card-head">
                  <Link to={`/${p.username}/${s.name}`} className="fh-mono" style={{ color: 'var(--fh-text)', fontWeight: 500, textDecoration: 'none' }}>
                    {s.name}
                  </Link>
                  <StatusChip visibility={s.visibility} />
                </div>
                <p style={{ margin: 0, color: 'var(--fh-text-2)', fontSize: 'var(--md-sys-typescale-body-small-size)' }}>
                  {fmt(m.home.recentLine, {
                    description: s.description || m.home.noDescription,
                    version: s.version,
                    when: relativeTime(s.updated_at),
                  })}
                </p>
                <CommandBar compact command={`fg ${p.username}/${s.name}`} />
              </div>
            </Card>
          ))}
        </div>
      ) : (
        <EmptyState icon="library_books" title={m.profile.emptyTitle} message={m.profile.emptyMessage} />
      )}
    </div>
  );
}
