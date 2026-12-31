import {
  Banknote, BookOpen, Car, Dumbbell, Gamepad2, Gift, HeartPulse, House, Laptop, PawPrint, Plane, ReceiptText,
  Repeat, ShoppingBag, Smartphone, Store, Tag, Utensils, Wrench, type LucideIcon,
} from 'lucide-react';

export const CATEGORY_ICONS: Record<string, { icon: LucideIcon; label: string }> = {
  tag: { icon: Tag, label: 'Etiqueta' },
  utensils: { icon: Utensils, label: 'Comida' },
  car: { icon: Car, label: 'Carro' },
  house: { icon: House, label: 'Casa' },
  receipt: { icon: ReceiptText, label: 'Conta' },
  gamepad: { icon: Gamepad2, label: 'Lazer' },
  heart: { icon: HeartPulse, label: 'Saúde' },
  bag: { icon: ShoppingBag, label: 'Compras' },
  book: { icon: BookOpen, label: 'Livro' },
  repeat: { icon: Repeat, label: 'Assinatura' },
  wrench: { icon: Wrench, label: 'Ferramenta' },
  banknote: { icon: Banknote, label: 'Dinheiro' },
  store: { icon: Store, label: 'Loja' },
  laptop: { icon: Laptop, label: 'Tecnologia' },
  phone: { icon: Smartphone, label: 'Celular' },
  plane: { icon: Plane, label: 'Viagem' },
  gift: { icon: Gift, label: 'Presente' },
  pet: { icon: PawPrint, label: 'Pet' },
  gym: { icon: Dumbbell, label: 'Academia' },
};

export function CategoryIcon({ name, size = 16 }: { name?: string; size?: number }) {
  const Icon = CATEGORY_ICONS[name ?? 'tag']?.icon ?? Tag;
  return <Icon size={size} aria-hidden />;
}

export const SOURCE_COLORS = [
  { value: 'blue', label: 'Azul' },
  { value: 'violet', label: 'Violeta' },
  { value: 'yellow', label: 'Amarelo' },
  { value: 'magenta', label: 'Rosa' },
  { value: 'gray', label: 'Cinza' },
];

export const Dot = ({ color }: { color?: string }) => <span className={`dot dot-${color ?? 'gray'}`} aria-hidden />;
