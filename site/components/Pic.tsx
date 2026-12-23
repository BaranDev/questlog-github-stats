/** A picture that follows the reader's day or night. */
export default function Pic({ day, night, w = 640, h = 256, alt }: { day: string; night: string; w?: number; h?: number; alt: string }) {
  return (
    <picture className="pix">
      <source media="(prefers-color-scheme: dark)" srcSet={night} suppressHydrationWarning />
      <img src={day} width={w} height={h} alt={alt} loading="lazy" />
    </picture>
  );
}
