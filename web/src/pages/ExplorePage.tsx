import { useEffect, useMemo, useState, type ReactNode } from 'react';
import { Link, useSearchParams } from 'react-router-dom';
import {
  Button,
  Card,
  Chip,
  CommandBar,
  EmptyState,
  ErrorState,
  FilterChip,
  Icon,
  PageHeader,
  SearchBar,
  SegmentedControl,
  Skeleton,
} from '../design';
import { ApiError } from '../api/client';
import { useExplore, usePopularTags, useSearch, type SearchSort } from '../api/hooks';
import type { SearchResult, Snippet } from '../api/types';
import { relativeTime } from '../validation';
import { fmt, m } from '../i18n/messages';

/**
 * Render text with the API's byte-range highlights wrapped
 * in <mark>. Ranges are UTF-8 byte offsets; we walk code
 * points so non-ASCII text lines up. Everything renders as
 * React text - no HTML is ever injected.
 */
export function highlighted(text: string, ranges: { start: number; end: number }[]): ReactNode {
  if (ranges.length === 0) return text;
  const sorted = [...ranges].sort((a, b) => a.start - b.start);
  const encoder = new TextEncoder();
  const parts: ReactNode[] = [];
  let bytePos = 0;
  let rangeIdx = 0;
  let buffer = '';
  let inMark = false;
  let key = 0;
  const flush = () => {
    if (buffer) {
      parts.push(inMark ? <mark key={key++}>{buffer}</mark> : <span key={key++}>{buffer}</span>);
      buffer = '';
    }
  };
  for (const ch of text) {
    while (rangeIdx < sorted.length && bytePos >= sorted[rangeIdx].end) rangeIdx++;
    const active = rangeIdx < sorted.length && bytePos >= sorted[rangeIdx].start && bytePos < sorted[rangeIdx].end;
    if (active !== inMark) {
      flush();
      inMark = active;
    }
    buffer += ch;
    bytePos += encoder.encode(ch).length;
  }
  flush();
  return parts;
}

function SnippetCard({ snippet, nameNode, descNode }: { snippet: Snippet; nameNode?: ReactNode; descNode?: ReactNode }) {
  const shownTags = snippet.tags.slice(0, 3);
  const extraTags = snippet.tags.length - shownTags.length;
  return (
    <Card variant="outlined">
      <div style={{ display: 'grid', gap: 'var(--fh-space-2)' }}>
        <div className="fh-card-head">
          <div style={{ minWidth: 0 }}>
            <Link to={`/${snippet.owner}/${snippet.name}`} className="fh-mono" style={{ color: 'var(--fh-text)', fontWeight: 500, textDecoration: 'none' }}>
              {nameNode ?? snippet.name}
            </Link>
            <div style={{ color: 'var(--fh-text-3)', fontSize: 'var(--md-sys-typescale-body-small-size)' }}>
              by {snippet.owner}
            </div>
          </div>
          <span className="fh-mono" style={{ color: 'var(--fh-text-3)', fontSize: 'var(--md-sys-typescale-body-small-size)' }} title={new Date(snippet.updated_at).toLocaleString()}>
            {relativeTime(snippet.updated_at)}
          </span>
        </div>
        <p style={{ margin: 0, color: 'var(--fh-text-2)', fontSize: 'var(--md-sys-typescale-body-small-size)' }}>
          {descNode ?? (snippet.description || m.home.noDescription)}
        </p>
        <CommandBar compact command={`fg ${snippet.owner}/${snippet.name}`} />
        <div className="fh-row-meta" style={{ color: 'var(--fh-text-3)', fontSize: 'var(--md-sys-typescale-body-small-size)' }}>
          <span className="fh-mono" style={{ display: 'inline-flex', alignItems: 'center', gap: 'var(--fh-space-1)' }}>
            <Icon name="star" /> {snippet.star_count}
          </span>
          <span className="fh-mono" style={{ display: 'inline-flex', alignItems: 'center', gap: 'var(--fh-space-1)' }}>
            <Icon name="call_split" /> {snippet.fork_count}
          </span>
          {shownTags.map((tag) => (
            <span key={tag} className="fh-tag-pill">
              #{tag}
            </span>
          ))}
          {extraTags > 0 ? <span className="fh-tag-pill">+{extraTags}</span> : null}
        </div>
      </div>
    </Card>
  );
}

const SORTS: { id: SearchSort; label: string }[] = [
  { id: 'relevance', label: m.explore.sortRelevance },
  { id: 'stars', label: m.explore.sortStars },
  { id: 'updated', label: m.explore.sortRecent },
];

export default function ExplorePage() {
  // The app bar search entry lands here with ?q=; adopt it
  // as the initial (and updated) query.
  const [searchParams] = useSearchParams();
  const [query, setQuery] = useState(() => searchParams.get('q') ?? '');
  const [seenParams, setSeenParams] = useState(searchParams);
  if (searchParams !== seenParams) {
    setSeenParams(searchParams);
    setQuery(searchParams.get('q') ?? '');
  }
  const [debounced, setDebounced] = useState(() => searchParams.get('q') ?? '');
  const [tag, setTag] = useState<string | null>(null);
  const [sort, setSort] = useState<SearchSort>('relevance');
  const [feed, setFeed] = useState<'recent' | 'popular'>('recent');
  useEffect(() => {
    const timer = window.setTimeout(() => setDebounced(query), 350);
    return () => window.clearTimeout(timer);
  }, [query]);

  const searching = debounced.trim().length > 0 || tag !== null;
  const search = useSearch(debounced, tag, sort);
  const explore = useExplore(feed);
  const popularTags = usePopularTags();

  const results: SearchResult[] = useMemo(
    () => search.data?.pages.flatMap((p) => p.results) ?? [],
    [search.data],
  );
  const feedItems: Snippet[] = useMemo(
    () => explore.data?.pages.flatMap((p) => p.snippets) ?? [],
    [explore.data],
  );

  return (
    <div style={{ display: 'grid', gap: 'var(--fh-space-4)' }}>
      <PageHeader title={m.explore.title} subtitle={m.explore.subtitle} />
      <SearchBar value={query} onChange={setQuery} placeholder={m.explore.searchPlaceholder} ariaLabel={m.explore.searchPlaceholder} />

      {popularTags.data && popularTags.data.tags.length > 0 ? (
        <div style={{ display: 'flex', gap: 'var(--fh-space-1)', flexWrap: 'wrap', alignItems: 'center' }}>
          <span style={{ color: 'var(--md-sys-color-on-surface-variant)' }}>{m.explore.popular}</span>
          {popularTags.data.tags.slice(0, 10).map(({ tag: t, count }) => (
            <span key={t} style={{ display: 'inline-flex', alignItems: 'center', gap: 'var(--fh-space-1)' }}>
              <Chip label={fmt(m.explore.tagWithCount, { tag: t, count })} onClick={() => setTag(tag === t ? null : t)} />
            </span>
          ))}
          {tag ? (
            <Button variant="text" onClick={() => setTag(null)}>
              {fmt(m.explore.clearTagFilter, { tag })}
            </Button>
          ) : null}
        </div>
      ) : null}

      {searching ? (
        <>
          <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--fh-space-2)' }}>
            <span style={{ flex: 1 }} />
            <SegmentedControl ariaLabel={m.explore.sortResults} options={SORTS} value={sort} onChange={setSort} />
          </div>
          {search.isPending ? (
            <Skeleton lines={4} />
          ) : search.isError ? (
            <ErrorState
              title={m.explore.searchFailed}
              message={search.error instanceof ApiError ? search.error.uiMessage : m.common.somethingWrongShort}
              retryLabel={m.common.retry}
              onRetry={() => void search.refetch()}
            />
          ) : results.length === 0 ? (
            <EmptyState icon="search" title={m.explore.noResultsTitle} message={m.explore.noResultsMessage} />
          ) : (
            <>
              <div className="fh-explore-grid fh-list-enter">
                {results.map(({ snippet, highlights }) => (
                  <SnippetCard
                    key={`${snippet.owner}/${snippet.name}`}
                    snippet={snippet}
                    nameNode={highlighted(snippet.name, highlights.filter((h) => h.field === 'name'))}
                    descNode={
                      snippet.description
                        ? highlighted(snippet.description, highlights.filter((h) => h.field === 'description'))
                        : undefined
                    }
                  />
                ))}
              </div>
              {search.hasNextPage ? (
                <p>
                  <Button variant="tonal" onClick={() => void search.fetchNextPage()} disabled={search.isFetchingNextPage}>
                    {search.isFetchingNextPage ? m.explore.loadingMore : m.explore.loadMore}
                  </Button>
                </p>
              ) : null}
            </>
          )}
        </>
      ) : (
        <>
          <div style={{ display: 'flex', gap: 'var(--fh-space-2)' }}>
            <md-chip-set aria-label={m.explore.feedLabel}>
              <FilterChip label={m.explore.feedRecent} selected={feed === 'recent'} onClick={() => setFeed('recent')} />
              <FilterChip label={m.explore.feedPopular} selected={feed === 'popular'} onClick={() => setFeed('popular')} />
            </md-chip-set>
          </div>
          {explore.isPending ? (
            <Skeleton lines={4} />
          ) : explore.isError ? (
            <ErrorState
              title={m.explore.loadFailed}
              message={explore.error instanceof ApiError ? explore.error.uiMessage : m.common.somethingWrongShort}
              retryLabel={m.common.retry}
              onRetry={() => void explore.refetch()}
            />
          ) : feedItems.length === 0 ? (
            <EmptyState icon="explore" title={m.explore.emptyTitle} message={m.explore.emptyMessage} />
          ) : (
            <>
              <div className="fh-explore-grid fh-list-enter">
                {feedItems.map((snippet) => (
                  <SnippetCard key={`${snippet.owner}/${snippet.name}`} snippet={snippet} />
                ))}
              </div>
              {explore.hasNextPage ? (
                <p>
                  <Button variant="tonal" onClick={() => void explore.fetchNextPage()} disabled={explore.isFetchingNextPage}>
                    {explore.isFetchingNextPage ? m.explore.loadingMore : m.explore.loadMore}
                  </Button>
                </p>
              ) : null}
            </>
          )}
        </>
      )}
    </div>
  );
}
