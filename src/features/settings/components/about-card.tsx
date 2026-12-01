import { useQuery } from "@tanstack/react-query";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { useT } from "@/i18n";
import { appInfoQuery } from "../api";
import { messages } from "../messages";

/** Version, backend, license and source. */
export function AboutCard() {
  const t = useT(messages);
  const { data } = useQuery(appInfoQuery);
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("about")}</CardTitle>
      </CardHeader>
      <CardContent>
        <dl className="grid grid-cols-[10rem_1fr] gap-x-4 gap-y-2 text-sm">
          <dt className="text-muted-foreground">{t("version")}</dt>
          <dd className="font-mono text-[13px]">{data?.version ?? "—"}</dd>
          <dt className="text-muted-foreground">{t("backend")}</dt>
          <dd>
            {data?.backend === "mock" ? (
              <Badge tone="warning">{t("mockData")}</Badge>
            ) : (
              <Badge tone="success">GenieX</Badge>
            )}
          </dd>
          <dt className="text-muted-foreground">{t("license")}</dt>
          <dd>{t("licenseValue")}</dd>
          <dt className="text-muted-foreground">{t("source")}</dt>
          <dd className="font-mono text-[13px]">github.com/eraflo/calcine</dd>
        </dl>
      </CardContent>
    </Card>
  );
}
