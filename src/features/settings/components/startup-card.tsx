import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Switch } from "@/components/ui/switch";
import { defineMessages, useT } from "@/i18n";
import { commands, unwrap } from "@/lib/api";
import { isWindows } from "@/lib/platform";

const strings = defineMessages({
  en: {
    startup: "Startup",
    autostart: "Start with Windows",
    autostartLinux: "Start when you log in",
    autostartHint: "Calcine opens in the tray so apps can use the API right away.",
  },
  fr: {
    startup: "Démarrage",
    autostart: "Lancer avec Windows",
    autostartLinux: "Lancer à l'ouverture de session",
    autostartHint:
      "Calcine s'ouvre dans la zone de notification pour que les applis puissent utiliser l'API tout de suite.",
  },
});

/** Start Calcine with the session, in the tray. */
export function StartupCard() {
  const t = useT(strings);
  const queryClient = useQueryClient();
  const enabled = useQuery({
    queryKey: ["autostart"],
    queryFn: () => unwrap(commands.autostartEnabled),
  });
  const toggle = useMutation({
    mutationFn: (value: boolean) => unwrap(() => commands.setAutostart(value)),
    onSettled: () => queryClient.invalidateQueries({ queryKey: ["autostart"] }),
  });

  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("startup")}</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-2">
        <div className="flex items-center justify-between gap-4">
          <label htmlFor="autostart" className="flex flex-col">
            <span className="text-sm">{t(isWindows ? "autostart" : "autostartLinux")}</span>
            <span className="text-[11px] text-muted-foreground">{t("autostartHint")}</span>
          </label>
          <Switch
            id="autostart"
            checked={enabled.data ?? false}
            disabled={enabled.isPending || toggle.isPending}
            onCheckedChange={(value) => toggle.mutate(value)}
          />
        </div>
        {(enabled.isError || toggle.isError) && (
          <p className="text-xs text-destructive">{(enabled.error ?? toggle.error)?.message}</p>
        )}
      </CardContent>
    </Card>
  );
}
