#!/usr/bin/env python3
"""Reproduce the French day-ahead price summaries and figure in the paper.

Downloads the Ember CC BY 4.0 hourly workbook unless --input is supplied.
Only France.csv is read; the source archive is not committed to this repo.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import io
import math
import urllib.request
import zipfile
from collections import defaultdict
from pathlib import Path

URL = "https://files.ember-energy.org/public-downloads/price/outputs/european_wholesale_electricity_price_data_hourly.zip"
ROOT = Path(__file__).resolve().parent
YEARS = range(2015, 2026)


def load_rows(path: Path | None):
    if path:
        raw = path.read_bytes()
    else:
        req = urllib.request.Request(URL, headers={"User-Agent": "dlc-power-research/1.0"})
        with urllib.request.urlopen(req, timeout=120) as response:
            raw = response.read()
    digest = hashlib.sha256(raw).hexdigest()
    with zipfile.ZipFile(io.BytesIO(raw)) as archive:
        with archive.open("France.csv") as stream:
            rows = list(csv.DictReader(io.TextIOWrapper(stream, encoding="utf-8")))
    data = defaultdict(list)
    for row in rows:
        year = int(row["Datetime (UTC)"][:4])
        if year not in YEARS:
            continue
        price = row["Price (EUR/MWhe)"]
        data[year].append(None if not price else float(price))
    return data, digest


def quantile(values, q):
    s = sorted(values)
    x = (len(s) - 1) * q
    lo, hi = math.floor(x), math.ceil(x)
    return s[lo] + (s[hi] - s[lo]) * (x - lo)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--input", type=Path, help="local Ember ZIP (otherwise downloaded)")
    args = parser.parse_args()
    data, digest = load_rows(args.input)
    if set(data) != set(YEARS):
        raise SystemExit(f"Expected complete years 2015-2025; got {sorted(data)}")
    records = []
    all_values = []
    for year in YEARS:
        values = [v for v in data[year] if v is not None]
        expected = 8784 if year in (2016, 2020, 2024) else 8760
        if len(data[year]) != expected:
            raise SystemExit(f"{year}: expected {expected} hourly rows, got {len(data[year])}")
        record = {
            "year": year, "hours": len(data[year]), "missing": len(data[year]) - len(values),
            "negative_hours": sum(v < 0 for v in values),
            "negative_share_pct": 100 * sum(v < 0 for v in values) / len(values),
            "min_eur_mwh": min(values), "mean_eur_mwh": sum(values) / len(values),
            "median_eur_mwh": quantile(values, .5), "p95_eur_mwh": quantile(values, .95),
            "max_eur_mwh": max(values),
        }
        records.append(record)
        all_values.extend(values)
    out = ROOT / "results" / "annual_summary.csv"
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("w", newline="", encoding="utf-8") as f:
        writer = csv.DictWriter(f, fieldnames=records[0].keys())
        writer.writeheader(); writer.writerows(records)
    (out.parent / "source_manifest.txt").write_text(
        f"provider=Ember European Wholesale Electricity Price Data\nurl={URL}\n"
        f"archive_sha256={digest}\nperiod_utc=2015-01-01/2025-12-31\n"
        f"country=France\nsource_unit=EUR/MWh\nrows={sum(r['hours'] for r in records)}\n",
        encoding="utf-8",
    )
    print(f"source_sha256={digest}")
    print(f"observations={len(all_values)} missing={sum(r['missing'] for r in records)}")
    print(f"negative={sum(v < 0 for v in all_values)} share_pct={100*sum(v < 0 for v in all_values)/len(all_values):.6f}")
    print(f"min={min(all_values):.2f} max={max(all_values):.2f} mean={sum(all_values)/len(all_values):.4f} median={quantile(all_values,.5):.2f} p95={quantile(all_values,.95):.2f} p99={quantile(all_values,.99):.2f}")
    print(out)
    try:
        import matplotlib.pyplot as plt
    except ImportError as exc:
        raise SystemExit("Install matplotlib to regenerate figures: python -m pip install matplotlib") from exc
    (ROOT / "figures").mkdir(parents=True, exist_ok=True)
    fig, ax = plt.subplots(figsize=(7.1, 3.2))
    ax.boxplot([[v for v in data[y] if v is not None] for y in YEARS],
               tick_labels=list(YEARS), showfliers=False, whis=(5, 95), patch_artist=True,
               boxprops={"facecolor": "#d8e9f4", "edgecolor": "#205b7a"},
               medianprops={"color": "#b44136", "linewidth": 1.4},
               whiskerprops={"color": "#205b7a"}, capprops={"color": "#205b7a"})
    ax.axhline(0, color="black", linewidth=.8)
    ax.set_ylabel("Prix (€/MWh)")
    ax.set_xlabel("Année de livraison (heure UTC)")
    ax.set_title("France : prix day-ahead horaires, 2015–2025")
    ax.grid(axis="y", alpha=.2)
    fig.tight_layout()
    fig.savefig(ROOT / "figures" / "france_prices.pdf", bbox_inches="tight")
    fig.savefig(ROOT / "figures" / "france_prices.png", dpi=180, bbox_inches="tight")
    plt.close(fig)


if __name__ == "__main__":
    main()
