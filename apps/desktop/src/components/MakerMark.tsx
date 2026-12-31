/** The 9ECO mark, the team behind 9Hub. The "9" takes the text color: navy on light, white on dark. */
export function MakerMark({ className }: { className?: string }) {
  return (
    <svg viewBox="208 340 836 574" role="img" aria-label="9ECO" className={className}>
      <path
        fill="currentColor"
        fillRule="evenodd"
        d="M683 340 772 468 493 914H321L443 724H335C255 724 208 650 208 556 208 438 303 340 417 340ZM397 463C362 463 341 487 338 522L335 557C334 580 347 595 370 595H532C562 595 579 570 580 535L582 468Q583 463 578 463Z"
      />
      <path fill="#019a4d" d="M718 340H1044L966 472H806ZM743 569H989L910 702H661ZM610 782H975L896 914H527Z" />
    </svg>
  );
}
