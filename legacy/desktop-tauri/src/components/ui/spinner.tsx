import { IconRefresh } from '@tabler/icons-react';
import { cva, type VariantProps } from "class-variance-authority"

import { cn } from "@/lib/utils"

const spinnerVariants = cva("animate-spin", {
  variants: {
    size: {
      default: "size-4",
      sm: "size-3.5",
      lg: "size-6",
    },
  },
  defaultVariants: {
    size: "default",
  },
})

interface SpinnerProps extends Omit<React.ComponentProps<"svg">, "size">, VariantProps<typeof spinnerVariants> {}

function Spinner({ className, size, ...props }: SpinnerProps) {
  return (
    <IconRefresh
      data-slot="spinner"
      role="status"
      aria-label="Loading"
      className={cn(spinnerVariants({ size, className }))}
      {...props}
    />
  )
}

export { Spinner }
