import { Button } from '@/components/ui/button';
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from '@/components/ui/collapsible';
import { ExternalAnchor } from '@/components/ui/custom/external-anchor';
import { ScrollArea } from '@/components/ui/scroll-area';
import {
  ThirdPartyPackage,
  thirdPartyPackages,
} from '@/lib/third-party-notices';
import { uniq } from '@/lib/utils';
import { ChevronDown, ExternalLink } from 'lucide-react';
import { FC, useState } from 'react';
import Markdown from 'react-markdown';

export const ThirdPartyLicensesDisplay: FC = () => (
  <div className="flex h-full flex-col gap-4">
    <p className="text-sm">
      Depending on the platform, Annimate contains the following third-party
      software:
    </p>

    <ScrollArea className="flex-1 rounded-md border p-3">
      <ul className="m-1">
        {thirdPartyPackages.map((pkg) => (
          <li key={`${pkg.name}@${pkg.version}`}>
            <PackageDisplay pkg={pkg} />
          </li>
        ))}
      </ul>
    </ScrollArea>
  </div>
);

type PackageDisplayProps = {
  pkg: ThirdPartyPackage;
};

const PackageDisplay: FC<PackageDisplayProps> = ({
  pkg: { licenses, name, note, url, version },
}) => {
  const [open, setOpen] = useState(false);

  const licenseNames = uniq(licenses.map(({ name }) => name));

  return (
    <Collapsible onOpenChange={setOpen} open={open}>
      <div className="flex">
        <CollapsibleTrigger asChild>
          <Button
            className="h-8 w-0 flex-1 px-2 [&[data-state=open]>svg]:rotate-180"
            variant="ghost"
          >
            <div className="flex w-0 flex-1 gap-2">
              <span className="truncate">{name}</span>
              <span className="text-muted-foreground max-w-1/2 shrink-0 truncate font-normal">
                {version}
              </span>
            </div>

            <span className="text-muted-foreground ml-2 max-w-1/2 truncate font-normal">
              {licenseNames.join(', ')}
            </span>

            <ChevronDown className="ml-2 size-4 transition-transform" />
          </Button>
        </CollapsibleTrigger>
      </div>

      {/* Only render when open because the content measures itself even when closed, which is slow for many packages */}
      {open && (
        <CollapsibleContent className="my-1 flex px-2 text-sm">
          <div className="flex w-0 flex-1 flex-col gap-2">
            {url !== undefined && (
              <div className="flex">
                <Button asChild className="h-5 min-w-0 p-0" variant="link">
                  <ExternalAnchor href={url}>
                    <ExternalLink className="mr-2 size-4 shrink-0" />
                    <span className="truncate">{url}</span>
                  </ExternalAnchor>
                </Button>
              </div>
            )}

            {note !== undefined && (
              <div className="prose prose-sm dark:prose-invert prose-p:text-foreground prose-a:text-blue-800 max-w-none cursor-text break-words select-text">
                <Markdown components={{ a: ExternalAnchor }}>{note}</Markdown>
              </div>
            )}

            {licenseNames.map((licenseName) => (
              <div key={licenseName} className="flex flex-col gap-2">
                {licenseNames.length > 1 && (
                  <h3 className="text-muted-foreground mt-2 break-words">
                    {licenseName}
                  </h3>
                )}

                {licenses
                  .filter(({ name }) => name === licenseName)
                  .map(({ text }, index) => (
                    <pre
                      key={index}
                      className="cursor-text rounded-md border p-3 text-xs break-words whitespace-pre-wrap select-text"
                    >
                      {text}
                    </pre>
                  ))}
              </div>
            ))}
          </div>
        </CollapsibleContent>
      )}
    </Collapsible>
  );
};
