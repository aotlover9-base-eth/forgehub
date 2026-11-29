import { lazy, Suspense, useEffect, useState, type ReactNode } from 'react';
import { domAnimation, LazyMotion, MotionConfig } from 'motion/react';
import * as motion from 'motion/react-m';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  createBrowserRouter,
  Navigate,
  Outlet,
  RouterProvider,
  useLocation,
  useNavigate,
} from 'react-router-dom';
import {
  AppShell,
  Button,
  ConfirmDialog,
  Fab,
  Icon,
  Menu,
  Skeleton,
  ToastProvider,
  useWidthClass,
  type NavItem,
} from './design';
import { useLogout, useMe } from './api/hooks';
import { fmt, m } from './i18n/messages';
import { ErrorBoundary } from './ErrorBoundary';
import LandingPage from './pages/LandingPage';

// Route-level code splitting: all secondary & heavy screens load
// on demand so the initial bundle stays within budget.
const LoginPage = lazy(() => import('./pages/LoginPage'));
const SignupPage = lazy(() => import('./pages/SignupPage'));
const DashboardPage = lazy(() => import('./pages/DashboardPage'));
const ForgotPasswordPage = lazy(() => import('./pages/ForgotPasswordPage'));
const ResetPasswordPage = lazy(() => import('./pages/ResetPasswordPage'));
const NotFoundPage = lazy(() => import('./pages/NotFoundPage'));
const HomePage = lazy(() => import('./pages/HomePage'));
const CollectionPage = lazy(() => import('./pages/CollectionPage'));
const EditorPage = lazy(() => import('./pages/EditorPage'));
const SnippetPage = lazy(() => import('./pages/SnippetPage'));
const ExplorePage = lazy(() => import('./pages/ExplorePage'));
const ProfilePage = lazy(() => import('./pages/ProfilePage'));
const SettingsPage = lazy(() => import('./pages/SettingsPage'));
const DevicePage = lazy(() => import('./pages/DevicePage'));
const DesignPage = lazy(() => import('./pages/DesignPage'));
const RtlTestPage = lazy(() => import('./pages/RtlTestPage'));

const NAV_ITEMS: NavItem[] = [
  { id: 'home', label: m.nav.home, icon: 'home', href: '/home' },
  { id: 'explore', label: m.nav.explore, icon: 'explore', href: '/explore' },
  { id: 'library', label: m.nav.library, icon: 'library_books', href: '/dashboard' },
  { id: 'profile', label: m.nav.profile, icon: 'person', href: '/profile' },
];

/** Gate for signed-in screens: waits for /me, then either
 * renders or redirects to login with a return URL. */
function RequireAuth({ children }: { children: ReactNode }) {
  const me = useMe();
  const location = useLocation();
  if (me.isPending) return null;
  if (!me.data) {
    return <Navigate to={`/login?return=${encodeURIComponent(location.pathname)}`} replace />;
  }
  return <>{children}</>;
}

/** /profile sends you to your own public profile. */
function OwnProfile() {
  const me = useMe();
  if (me.isPending) return null;
  if (!me.data) return <Navigate to="/login?return=/profile" replace />;
  return <Navigate to={`/${me.data.username}`} replace />;
}

/** A slim banner that appears when the browser goes offline. */
function OfflineBanner() {
  const [offline, setOffline] = useState(() => !navigator.onLine);
  useEffect(() => {
    const on = () => setOffline(false);
    const off = () => setOffline(true);
    window.addEventListener('online', on);
    window.addEventListener('offline', off);
    return () => {
      window.removeEventListener('online', on);
      window.removeEventListener('offline', off);
    };
  }, []);
  if (!offline) return null;
  return (
    <div className="fh-offline" role="status">
      <Icon name="info" /> {m.nav.offline}
    </div>
  );
}

const STATIC_TITLES: Record<string, string> = {
  '/login': m.titles.login,
  '/signup': m.titles.signup,
  '/forgot-password': m.titles.forgot,
  '/reset-password': m.titles.reset,
  '/home': m.titles.home,
  '/dashboard': m.titles.library,
  '/explore': m.titles.explore,
  '/new': m.titles.newSnippet,
  '/settings': m.titles.settings,
  '/device': m.titles.device,
  '/profile': m.titles.profile,
};

function titleForPath(pathname: string): string {
  if (STATIC_TITLES[pathname]) return STATIC_TITLES[pathname];
  const edit = /^\/([^/]+)\/([^/]+)\/edit$/.exec(pathname);
  if (edit) return fmt(m.titles.edit, { name: edit[2] });
  const collection = /^\/collections\/([^/]+)\/([^/]+)$/.exec(pathname);
  if (collection) return fmt(m.titles.collection, { name: collection[2], owner: collection[1] });
  const snippet = /^\/([^/]+)\/([^/]+)$/.exec(pathname);
  if (snippet) return fmt(m.titles.snippet, { name: snippet[2], owner: snippet[1] });
  const profile = /^\/([^/]+)$/.exec(pathname);
  if (profile) return fmt(m.titles.userProfile, { username: profile[1] });
  return m.titles.notFound;
}

/** Per-route document titles (Peak A7). */
function usePageTitle() {
  const { pathname } = useLocation();
  useEffect(() => {
    document.title = titleForPath(pathname);
  }, [pathname]);
}

function Shell() {
  const navigate = useNavigate();
  const location = useLocation();
  const me = useMe();
  const logout = useLogout();
  const widthClass = useWidthClass();
  const [helpOpen, setHelpOpen] = useState(false);
  usePageTitle();
  // The FAB lives on the two screens where creating is the
  // primary action: your Library and your own profile.
  const showFab =
    Boolean(me.data) &&
    (location.pathname === '/dashboard' || location.pathname === `/${me.data?.username}`);
  const footerItems: NavItem[] = me.data
    ? [{ id: 'settings', label: m.nav.settings, icon: 'settings', href: '/settings' }]
    : [];

  // Which nav item is "here": Profile on your own profile,
  // Settings when on /settings, otherwise the matching section.
  const active: string | null =
    me.data && location.pathname === `/${me.data.username}`
      ? 'profile'
      : location.pathname.startsWith('/settings')
        ? 'settings'
        : (NAV_ITEMS.find((item) => location.pathname.startsWith(item.href))?.id ?? null);

  // Minimal keyboard shortcuts (? opens help, n creates, / searches, Cmd/Ctrl+K jumps to Explore).
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        navigate('/explore');
        return;
      }
      const typing = e.composedPath().some((node) => {
        if (!(node instanceof HTMLElement)) return false;
        return (
          node instanceof HTMLInputElement ||
          node instanceof HTMLTextAreaElement ||
          node instanceof HTMLSelectElement ||
          node.isContentEditable ||
          node.tagName.endsWith('TEXT-FIELD')
        );
      });
      if (typing || e.metaKey || e.ctrlKey || e.altKey) return;
      if (e.key === 'n') {
        e.preventDefault();
        navigate('/new');
      } else if (e.key === '?') {
        e.preventDefault();
        setHelpOpen(true);
      } else if (e.key === '/') {
        const input = document.querySelector<HTMLInputElement>('.fh-searchbar__input');
        if (input) {
          e.preventDefault();
          input.focus();
        }
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [navigate]);

  return (
    <AppShell
      title="ForgeHub"
      navItems={NAV_ITEMS}
      footerItems={footerItems}
      activeId={active}
      onNavigate={(item) => navigate(item.href)}
      onBrandClick={() => navigate(me.data ? '/home' : '/')}
      actions={
        <>
          <button
            type="button"
            className="fh-topbar__search"
            title={m.nav.searchPublicSnippets}
            onClick={() => navigate('/explore')}
          >
            <Icon name="search" />
            <span className="fh-topbar__search-label">{m.nav.searchPublicSnippets}</span>
            <kbd className="fh-topbar__kbd" aria-hidden="true">{m.design.searchShortcutHint}</kbd>
          </button>
          {me.data ? (
            <Menu
              buttonLabel={fmt(m.nav.accountMenuFor, { username: me.data.username })}
              buttonIcon="account_circle"
              items={[
                { id: 'profile', label: fmt(m.nav.profileWithName, { username: me.data.username }), icon: 'person' },
                { id: 'settings', label: m.nav.settings, icon: 'settings' },
                { id: 'logout', label: m.nav.logOut, icon: 'logout' },
              ]}
              onSelect={(id) => {
                if (!me.data) return;
                if (id === 'profile') navigate(`/${me.data.username}`);
                else if (id === 'settings') navigate('/settings');
                else if (id === 'logout')
                  logout.mutate(undefined, { onSuccess: () => navigate('/') });
              }}
            />
          ) : (
            <Button variant="text" onClick={() => navigate('/login')}>
              {m.nav.logIn}
            </Button>
          )}
        </>
      }
      fab={
        showFab ? (
          <span className="fh-fab">
            <Fab
              icon="add"
              label={m.nav.newSnippet}
              text={widthClass === 'expanded' ? m.nav.newSnippet : undefined}
              onClick={() => navigate('/new')}
            />
          </span>
        ) : undefined
      }
      scrollKey={location.pathname}
    >
      <OfflineBanner />
      <ErrorBoundary>
        <Suspense fallback={<Skeleton lines={4} />}>
          <motion.div
            key={location.pathname}
            className="fh-route"
            initial={{ opacity: 0, y: 6 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.16, ease: 'easeOut' }}
          >
            <Outlet />
          </motion.div>
        </Suspense>
      </ErrorBoundary>
      <footer className="fh-footer">
        <span>{m.nav.footerTagline}</span>
        <a href="https://github.com/aotlover9-base-eth/forgehub" target="_blank" rel="noreferrer">
          {m.nav.footerSource}
        </a>
        <span>{m.nav.footerPrivacy}</span>
      </footer>
      <ConfirmDialog
        open={helpOpen}
        headline={m.nav.helpTitle}
        content={
          <ul>
            <li>
              <strong>n</strong> - {m.nav.helpNew}
            </li>
            <li>
              <strong>/</strong> - {m.nav.helpSearch}
            </li>
            <li>
              <strong>?</strong> - {m.nav.helpThis}
            </li>
          </ul>
        }
        confirmLabel={m.nav.helpDone}
        cancelLabel={m.nav.helpClose}
        onConfirm={() => setHelpOpen(false)}
        onCancel={() => setHelpOpen(false)}
      />
    </AppShell>
  );
}

const router = createBrowserRouter([
  // The landing page is a standalone Obsidian scene with its
  // own hairline nav - it does not render inside the app shell.
  { path: '/', element: <LandingPage /> },
  {
    element: <Shell />,
    children: [
      { path: 'login', element: <LoginPage /> },
      { path: 'signup', element: <SignupPage /> },
      { path: 'forgot-password', element: <ForgotPasswordPage /> },
      { path: 'reset-password', element: <ResetPasswordPage /> },
      {
        path: 'home',
        element: (
          <RequireAuth>
            <HomePage />
          </RequireAuth>
        ),
      },
      {
        path: 'dashboard',
        element: (
          <RequireAuth>
            <DashboardPage />
          </RequireAuth>
        ),
      },
      {
        path: 'new',
        element: (
          <RequireAuth>
            <EditorPage />
          </RequireAuth>
        ),
      },
      { path: 'explore', element: <ExplorePage /> },
      { path: 'collections/:owner/:name', element: <CollectionPage /> },
      { path: 'device', element: <DevicePage /> },
      {
        path: 'settings',
        element: (
          <RequireAuth>
            <SettingsPage />
          </RequireAuth>
        ),
      },
      { path: 'profile', element: <OwnProfile /> },
      { path: ':username', element: <ProfilePage /> },
      { path: ':owner/:name', element: <SnippetPage /> },
      {
        path: ':owner/:name/edit',
        element: (
          <RequireAuth>
            <EditorPage />
          </RequireAuth>
        ),
      },
      ...(import.meta.env.DEV
        ? [
            { path: '__design', element: <DesignPage /> },
            { path: '__rtl', element: <RtlTestPage /> },
          ]
        : []),
      { path: '*', element: <NotFoundPage /> },
    ],
  },
]);

const queryClient = new QueryClient({
  defaultOptions: { queries: { staleTime: 30_000 } },
});

export default function App() {
  return (
    <MotionConfig reducedMotion="user">
      <LazyMotion features={domAnimation} strict>
        <QueryClientProvider client={queryClient}>
          <ToastProvider>
            <RouterProvider router={router} />
          </ToastProvider>
        </QueryClientProvider>
      </LazyMotion>
    </MotionConfig>
  );
}
