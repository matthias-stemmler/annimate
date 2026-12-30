import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/custom/spinner';
import {
  DialogClose,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { FC, lazy, useDeferredValue, useRef } from 'react';

// Loaded on demand because the notices are large and rarely needed
const ThirdPartyLicensesDisplay = lazy(async () => {
  const { ThirdPartyLicensesDisplay } =
    await import('@/components/dialogs/third-party-licenses-display');

  return { default: ThirdPartyLicensesDisplay };
});

export type ThirdPartyLicensesDialogProps = {
  onCloseAutoFocus?: (event: Event) => void;
};

export const ThirdPartyLicensesDialog: FC<ThirdPartyLicensesDialogProps> = ({
  onCloseAutoFocus,
}) => {
  const closeButtonRef = useRef<HTMLButtonElement>(null);

  return (
    <DialogContent
      aria-describedby={undefined}
      className="max-w-[calc(min(64rem,80vw))]"
      onCloseAutoFocus={onCloseAutoFocus}
      onOpenAutoFocus={(event) => {
        event.preventDefault();
        closeButtonRef.current?.focus();
      }}
    >
      <DialogHeader>
        <DialogTitle>Third-party licenses</DialogTitle>
      </DialogHeader>

      <div className="h-[60vh]">
        <LazyDisplay />
      </div>

      <DialogFooter>
        <DialogClose asChild>
          <Button ref={closeButtonRef} className="min-w-32" variant="secondary">
            Close
          </Button>
        </DialogClose>
      </DialogFooter>
    </DialogContent>
  );
};

const LazyDisplay: FC = () => {
  // Show a spinner while the display is being loaded and rendered in the background
  // `Suspense` would not be sufficient on its own because it only covers loading, but rendering all packages takes a while, too
  // `Suspense` is not necessary in addition because `useDeferredValue` covers both loading and rendering
  const showDisplay = useDeferredValue(true, false);
  return showDisplay ? <ThirdPartyLicensesDisplay /> : <LoadingDisplay />;
};

const LoadingDisplay: FC = () => (
  <div className="flex h-full items-center justify-center">
    <Spinner />
  </div>
);
