import { m } from '../../i18n/messages';
import * as motion from 'motion/react-m';
import { useEffect, useRef, type ReactNode } from 'react';
import { useWidthClass } from '../hooks';
import { Icon } from './core';

export type NavItem = {
  id: string;
  label: string;
  icon: string;
  href: string;
};

/**
 * Obsidian Precision app shell:
 * - Compact (<600): top bar + fixed bottom bar + optional compact FAB
 * - Medium (<840): top bar + 72px icon rail
 * - Expanded (>=840): 232px fixed left rail (brand top, Settings pinned bottom) + 56px top bar
 * Exactly one navigation element renders per width class.
 */
export function AppShell({
  title,
  navItems,
  footerItems = [],
  activeId,
  onNavigate,
  onBrandClick,
  actions,
  fab,
  scrollKey,
  children,
}: {
  title: string;
  navItems: NavItem[];
  footerItems?: NavItem[];
  activeId: string | null;
  onNavigate: (item: NavItem) => void;
  onBrandClick?: () => void;
  actions?: ReactNode;
  /** Floating action button: rendered on compact width only. */
  fab?: ReactNode;
  /** When this changes, the content column scrolls back to top. */
  scrollKey?: string;
  children: ReactNode;
}) {
  const widthClass = useWidthClass();
  const mainRef = useRef<HTMLElement>(null);
  useEffect(() => {
    mainRef.current?.scrollTo?.({ top: 0 });
  }, [scrollKey]);

  const navButton = (item: NavItem, showLabelBeside = false) => {
    const active = item.id === activeId;
    return (
      <button
        key={item.id}
        type="button"
        className={`fh-nav__item${active ? ' fh-nav__item--active' : ''}${showLabelBeside ? ' fh-nav__item--beside' : ''}`}
        aria-current={active ? 'page' : undefined}
        onClick={() => onNavigate(item)}
      >
        {showLabelBeside && active ? (
          <motion.span
            layoutId="fh-nav-active"
            className="fh-nav__active-bar"
            transition={{ type: 'spring', stiffness: 500, damping: 40 }}
            aria-hidden="true"
          />
        ) : null}
        <span className="fh-nav__pill">
          <Icon name={item.icon} filled={active} />
        </span>
        <span className="fh-nav__label">{item.label}</span>
      </button>
    );
  };

  const brandBlock = onBrandClick ? (
    <button type="button" className="fh-rail__brand" onClick={onBrandClick}>
      <Icon name="terminal" className="fh-rail__brand-icon" />
      <span>{title}</span>
    </button>
  ) : (
    <div className="fh-rail__brand">
      <Icon name="terminal" className="fh-rail__brand-icon" />
      <span>{title}</span>
    </div>
  );

  return (
    <div className={`fh-shell fh-shell--${widthClass} fh-app`}>
      <header className="fh-topbar">
        {widthClass === 'expanded' ? (
          <span className="fh-topbar__spacer" />
        ) : (
          <span className="fh-topbar__title">{title}</span>
        )}
        <span className="fh-topbar__actions">{actions}</span>
      </header>
      {widthClass === 'expanded' ? (
        <nav className="fh-nav fh-nav--extended" aria-label={m.design.mainNav}>
          {brandBlock}
          <div className="fh-nav__group">{navItems.map((item) => navButton(item, true))}</div>
          {footerItems.length > 0 ? (
            <div className="fh-nav__footer">{footerItems.map((item) => navButton(item, true))}</div>
          ) : null}
        </nav>
      ) : widthClass === 'medium' ? (
        <nav className="fh-nav fh-nav--rail" aria-label={m.design.mainNav}>
          <div className="fh-nav__group">{navItems.map((item) => navButton(item))}</div>
          {footerItems.length > 0 ? (
            <div className="fh-nav__footer">{footerItems.map((item) => navButton(item))}</div>
          ) : null}
        </nav>
      ) : null}
      <main className="fh-shell__main" ref={mainRef}>
        {children}
        {widthClass === 'compact' ? fab : null}
      </main>
      {widthClass === 'compact' ? (
        <nav className="fh-nav fh-nav--bar" aria-label={m.design.mainNav}>
          {navItems.map((item) => navButton(item))}
        </nav>
      ) : null}
    </div>
  );
}
