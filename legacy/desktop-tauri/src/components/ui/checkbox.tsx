"use client"

import { IconCheck} from '@tabler/icons-react';




import * as React from "react"
import { Checkbox as CheckboxPrimitive } from "@base-ui/react/checkbox"


import { cn } from "@/lib/utils"

function Checkbox({ className, ...props }: CheckboxPrimitive.Root.Props) {
  return (
    <CheckboxPrimitive.Root
      data-slot="checkbox"
      className={cn(
        "peer relative flex size-4 shrink-0 items-center justify-center rounded-[4px] border border-border shadow-xs transition-shadow outline-none after:absolute after:-inset-x-3 after:-inset-y-2 disabled:cursor-not-allowed disabled:opacity-50 group-has-disabled/field:opacity-50",
        "focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50",
        "aria-invalid:border-error-solid aria-invalid:ring-[3px] aria-invalid:ring-red-500/20 aria-invalid:aria-checked:border-primary dark:aria-invalid:border-error-solid/50 dark:aria-invalid:ring-red-500/40",
        "dark:bg-muted/30 data-checked:bg-primary dark:data-checked:bg-primary data-checked:text-primary-foreground dark:data-checked:text-primary-foreground data-checked:border-primary dark:data-checked:border-primary",
        className
      )}
      {...props}
    >
      <CheckboxPrimitive.Indicator
        data-slot="checkbox-indicator"
        className="grid place-content-center text-current transition-none"
      >
        <IconCheck strokeWidth={1.5} className="size-3.5" />
      </CheckboxPrimitive.Indicator>
    </CheckboxPrimitive.Root>
  )
}

export { Checkbox }
