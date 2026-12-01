import { useMutation, useQuery } from "@tanstack/react-query";
import { FolderOpen, Trash2 } from "lucide-react";
import { useState } from "react";
import { ConfirmDialog } from "@/components/calcine/feedback/confirm-dialog";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/field";
import { hardwareQuery } from "@/features/hardware/api";
import { modelsQuery, useCleanModels } from "@/features/library/api";
import { useT } from "@/i18n";
import { commands, unwrap } from "@/lib/api";
import { formatBytes, totalBytes } from "@/lib/format";
import { messages } from "../messages";
import { Row } from "./row";

/** The models folder, the space it takes, and deleting every model. */
export function StorageCard() {
  const t = useT(messages);
  const { data: hardware } = useQuery(hardwareQuery);
  const { data: models = [] } = useQuery(modelsQuery);
  const openFolder = useMutation({ mutationFn: () => unwrap(commands.openModelsFolder) });
  const clean = useCleanModels();
  const [confirming, setConfirming] = useState(false);
  const [typed, setTyped] = useState("");
  const disk = hardware?.modelsDisk;
  const used = formatBytes(totalBytes(models.map((model) => model.sizeBytes)));

  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("storage")}</CardTitle>
        <CardDescription>{t("storageHint")}</CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-4">
        <Row label={t("modelsFolder")}>
          <div className="flex min-w-0 items-center gap-2">
            <div className="flex min-w-0 flex-col items-end">
              <span className="truncate font-mono text-xs" title={disk?.path}>
                {disk?.path ?? "—"}
              </span>
              <span className="text-[11px] text-muted-foreground">
                {t.plural("modelsUsing", models.length, { size: used })}
                {disk &&
                  ` · ${t("diskFree", {
                    free: formatBytes(disk.availableBytes),
                    total: formatBytes(disk.totalBytes),
                  })}`}
              </span>
            </div>
            <Button size="sm" variant="secondary" onClick={() => openFolder.mutate()}>
              <FolderOpen />
              {t("openFolder")}
            </Button>
          </div>
        </Row>
        {openFolder.isError && (
          <p className="text-xs text-destructive">{openFolder.error.message}</p>
        )}

        <div className="flex flex-col gap-3 rounded-md border border-destructive/40 p-3">
          <p className="text-xs font-medium tracking-wide text-destructive uppercase">
            {t("dangerZone")}
          </p>
          <div className="flex items-center gap-3">
            <p className="min-w-0 flex-1 text-xs text-muted-foreground">
              {t("cleanHint", { size: used })}
            </p>
            <Button
              size="sm"
              variant="destructive"
              disabled={models.length === 0}
              onClick={() => {
                setTyped("");
                setConfirming(true);
              }}
            >
              <Trash2 />
              {t("clean")}
            </Button>
          </div>
        </div>

        <ConfirmDialog
          open={confirming}
          onOpenChange={setConfirming}
          title={t("cleanTitle")}
          confirmLabel={t("cleanConfirm")}
          destructive
          busy={clean.isPending || typed.trim().toLowerCase() !== t("cleanWord")}
          onConfirm={() => clean.mutate(undefined, { onSuccess: () => setConfirming(false) })}
        >
          <p>{t("cleanBody", { count: models.length, size: used })}</p>
          <label htmlFor="clean-confirm" className="mt-3 block text-xs">
            {t("cleanConfirmLabel", { word: t("cleanWord") })}
          </label>
          <Input
            id="clean-confirm"
            className="mt-1.5"
            value={typed}
            onChange={(event) => setTyped(event.target.value)}
            placeholder={t("cleanWord")}
            autoComplete="off"
          />
          {clean.isError && <p className="mt-2 text-destructive">{clean.error.message}</p>}
        </ConfirmDialog>
      </CardContent>
    </Card>
  );
}
