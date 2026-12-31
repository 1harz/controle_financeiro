import { useEffect, useLayoutEffect, useState, type RefObject } from 'react';

/** Fecha ao clicar fora. */
export function useClickAway(root: RefObject<HTMLElement | null>, open: boolean, close: () => void) {
  useEffect(() => {
    if (!open) return;
    const onDown = (event: PointerEvent) => {
      if (!root.current?.contains(event.target as Node)) close();
    };
    document.addEventListener('pointerdown', onDown);
    return () => document.removeEventListener('pointerdown', onDown);
  });
}

/** Abre para cima quando não cabe embaixo e há mais espaço no alto. */
export function useOpensUp(root: RefObject<HTMLElement | null>, popup: RefObject<HTMLElement | null>, open: boolean) {
  const [up, setUp] = useState(false);
  useLayoutEffect(() => {
    const button = root.current?.querySelector('button')?.getBoundingClientRect();
    if (!open || !button || !popup.current) return;
    const below = innerHeight - button.bottom;
    setUp(popup.current.offsetHeight + 12 > below && button.top > below);
  }, [open, root, popup]);
  return up;
}
