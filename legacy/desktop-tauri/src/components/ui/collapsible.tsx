"use client"

import { Collapsible as CollapsiblePrimitive } from "@base-ui/react/collapsible"
import { Slot } from "@radix-ui/react-slot"
import * as React from "react"

function Collapsible({ ...props }: CollapsiblePrimitive.Root.Props) {
  return <CollapsiblePrimitive.Root data-slot="collapsible" {...props} />
}

function CollapsibleTrigger({ asChild, ...props }: CollapsiblePrimitive.Trigger.Props & { asChild?: boolean }) {
  if (asChild) {
    return (
      <CollapsiblePrimitive.Trigger data-slot="collapsible-trigger" render={<Slot />} {...props} />
    )
  }
  return (
    <CollapsiblePrimitive.Trigger data-slot="collapsible-trigger" {...props} />
  )
}

function CollapsibleContent({ ...props }: CollapsiblePrimitive.Panel.Props) {
  return (
    <CollapsiblePrimitive.Panel data-slot="collapsible-content" {...props} />
  )
}

export { Collapsible, CollapsibleTrigger, CollapsibleContent }
