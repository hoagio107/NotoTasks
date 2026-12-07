import * as React from "react"
import { Input as InputPrimitive } from "@base-ui/react/input"

import { cn } from "@/lib/utils"

const Input = React.forwardRef<HTMLInputElement, React.ComponentProps<"input">>(({ className, type, ...props }, ref) => {
  return (
    <InputPrimitive
      ref={ref}
      type={type}
      data-slot="input"
      className={cn(
        "file:text-foreground text-foreground placeholder:text-muted-foreground dark:bg-muted/30 border-border h-9 w-full min-w-0 rounded-md border bg-transparent px-3 py-1 text-md transition-[color,box-shadow] outline-none file:inline-flex file:h-7 file:border-0 file:bg-transparent file:text-sm file:font-medium disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 md:text-sm",
        "focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50",
        "aria-invalid:border-error-solid aria-invalid:ring-[3px] aria-invalid:ring-red-500/20 dark:aria-invalid:border-error-solid/50 dark:aria-invalid:ring-red-500/40",
        className
      )}
      {...props}
    />
  )
})
Input.displayName = "Input"

export { Input }
