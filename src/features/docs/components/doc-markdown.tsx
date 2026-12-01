import { memo } from "react";
import Markdown, { type Components } from "react-markdown";
import remarkGfm from "remark-gfm";
import { CopyButton } from "@/components/calcine/actions/copy-button";
import { commands } from "@/lib/api";
import { type PageName, pageOfLink } from "../lib/pages";

/** A page of the reference. Links to other pages open them here. */
export const DocMarkdown = memo(function DocMarkdown({
  markdown,
  onOpenPage,
}: {
  markdown: string;
  onOpenPage: (page: PageName) => void;
}) {
  const components: Components = {
    a({ href, children }) {
      const page = pageOfLink(href);
      if (page) {
        return (
          <button type="button" className="text-info underline" onClick={() => onOpenPage(page)}>
            {children}
          </button>
        );
      }
      if (href?.startsWith("https://")) {
        return (
          <a
            href={href}
            onClick={(event) => {
              event.preventDefault();
              void commands.openUrl(href);
            }}
          >
            {children}
          </a>
        );
      }
      return <span>{children}</span>;
    },
    pre({ node, children, ...props }) {
      const code = node?.children[0];
      const text =
        code?.type === "element"
          ? code.children.map((child) => ("value" in child ? child.value : "")).join("")
          : "";
      return (
        <div className="group/code relative">
          <pre {...props}>{children}</pre>
          {text && (
            <CopyButton
              value={text.trimEnd()}
              className="absolute top-1.5 right-1.5 size-7 opacity-0 transition-opacity group-hover/code:opacity-100"
            />
          )}
        </div>
      );
    },
    table({ children }) {
      return (
        <div className="overflow-x-auto">
          <table>{children}</table>
        </div>
      );
    },
  };
  return (
    <div className="markdown docs-markdown text-sm leading-relaxed">
      <Markdown remarkPlugins={[remarkGfm]} components={components}>
        {markdown}
      </Markdown>
    </div>
  );
});
