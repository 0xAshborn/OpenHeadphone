import { Switch } from "@/components/ui/switch";
import type { FeatureToggleOption } from "../types/headphone";

interface FeaturesCardProps {
  features: FeatureToggleOption[];
  featureStates: Record<string, boolean>;
  busy: boolean;
  onToggle: (featureId: string, enabled: boolean) => void;
}

export function FeaturesCard({
  features,
  featureStates,
  busy,
  onToggle,
}: FeaturesCardProps) {
  if (features.length === 0) return null;

  return (
    <section
      className={`settings-group grid grid-cols-1 ${
        features.length > 1 ? "md:grid-cols-2" : ""
      }`}
    >
      {features.map((feat, idx) => {
        const enabled = Boolean(featureStates[feat.id]);
        return (
          <div
            key={feat.id}
            className="flex items-center justify-between gap-4 px-4 py-3 xl:px-5 xl:py-3.5"
            style={
              idx > 0
                ? { borderLeft: "1px solid var(--border-subtle)" }
                : undefined
            }
          >
            <div className="min-w-0 pr-2">
              <div className="flex flex-wrap items-baseline gap-2">
                <span
                  className="text-[13.5px] font-semibold xl:text-[14.5px]"
                  style={{ color: "var(--text-ink)" }}
                >
                  {feat.label}
                </span>
                {feat.triggersReboot && (
                  <span
                    className="text-xs font-medium xl:text-[13px]"
                    style={{ color: "var(--crimson-text)" }}
                  >
                    Restarts headphones
                  </span>
                )}
              </div>
              <p
                className="mt-0.5 text-xs leading-snug xl:text-[13px]"
                style={{ color: "var(--text-muted)" }}
              >
                {feat.description}
              </p>
            </div>

            <Switch
              aria-label={feat.label}
              checked={enabled}
              disabled={busy}
              onCheckedChange={(checked) => onToggle(feat.id, checked)}
            />
          </div>
        );
      })}
    </section>
  );
}
