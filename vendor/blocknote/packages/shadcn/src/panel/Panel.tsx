import { assertEmpty } from "@blocknote/core";
import { ComponentProps } from "@blocknote/react";
import { forwardRef } from "react";

import { cn } from "../lib/utils.js";
import { useShadCNComponentsContext } from "../ShadCNComponentsContext.js";

export const Panel = forwardRef<
  HTMLDivElement,
  ComponentProps["FilePanel"]["Root"]
>((props, ref) => {
  const {
    className,
    tabs,
    defaultOpenTab,
    openTab,
    setOpenTab,
    loading: _loading, // TODO: implement loader
    ...rest
  } = props;

  assertEmpty(rest);

  const ShadCNComponents = useShadCNComponentsContext()!;

  return (
    <ShadCNComponents.Tabs.Tabs
      className={cn(className, "bg-popover text-popover-foreground border shadow-md max-w-screen rounded-lg p-2")}
      ref={ref}
      value={openTab}
      defaultValue={defaultOpenTab}
      onValueChange={setOpenTab}
    >
      {/*{loading && <LoadingOverlay visible={loading} />}*/}

      {tabs.length > 1 && (
        <ShadCNComponents.Tabs.TabsList>
          {tabs.map((tab) => (
            <ShadCNComponents.Tabs.TabsTrigger value={tab.name} key={tab.name}>
              {tab.name}
            </ShadCNComponents.Tabs.TabsTrigger>
          ))}
        </ShadCNComponents.Tabs.TabsList>
      )}

      {tabs.map((tab) => (
        <ShadCNComponents.Tabs.TabsContent value={tab.name} key={tab.name}>
          <div className={"pt-2 px-2 pb-2"}>
            {tab.tabPanel}
          </div>
        </ShadCNComponents.Tabs.TabsContent>
      ))}
    </ShadCNComponents.Tabs.Tabs>
  );
});
