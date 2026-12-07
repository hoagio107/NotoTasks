"use client"

import type * as React from "react"
import { IconCircleCheck, IconInfoCircle, IconAlertTriangle, IconSquareRoundedX, IconLoader2 } from '@tabler/icons-react'
import { Toaster as Sonner, type ToasterProps } from "sonner"

import { useNotesStore } from "@/stores/useNotesStore"
import { useMountedZIndex } from "./z-index-context"

const Toaster = ({ position = "bottom-right", ...props }: ToasterProps) => {
  const isDarkMode = useNotesStore((s) => s.isDarkMode)
  const zIndex = useMountedZIndex("popover")

  return (
    <Sonner
      position={position}
      theme={isDarkMode ? "dark" : "light"}
      className="toaster group"
      icons={{
        success: (
          <IconCircleCheck className="size-4" />
        ),
        info: (
          <IconInfoCircle className="size-4" />
        ),
        warning: (
          <IconAlertTriangle className="size-4" />
        ),
        error: (
          <IconSquareRoundedX className="size-4" />
        ),
        loading: (
          <IconLoader2 className="size-4 animate-spin" />
        ),
      }}
      style={
        {
          "--normal-bg": "hsl(var(--popover))",
          "--normal-text": "hsl(var(--popover-foreground))",
          "--normal-border": "hsl(var(--border))",
          "--border-radius": "var(--radius)",
          "--width": "356px",
          zIndex,
        } as React.CSSProperties
      }
      toastOptions={{
        classNames: {
          toast:
            "group toast !w-full !max-w-[356px] group-[.toaster]:bg-background group-[.toaster]:text-foreground group-[.toaster]:border-border group-[.toaster]:shadow-lg !rounded-xl group-[.toaster]:border",
          description: "group-[.toast]:text-muted-foreground",
          actionButton:
            "group-[.toast]:bg-primary group-[.toast]:text-primary-foreground",
          cancelButton:
            "group-[.toast]:bg-muted group-[.toast]:text-muted-foreground",
        },
      }}
      {...props}
    />
  )
}

export { Toaster }
