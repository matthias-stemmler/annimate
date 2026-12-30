import { openUrl } from '@/lib/api';
import { FC, JSX } from 'react';

export const ExternalAnchor: FC<JSX.IntrinsicElements['a']> = (props) => (
  <a
    {...props}
    onClick={(event) => {
      event.preventDefault();

      if (props.href !== undefined) {
        openUrl(props.href);
      }
    }}
  />
);
