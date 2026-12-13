#!/usr/bin/env python3
"""Sincroniza ROADMAP.md (raiz) com docs/progresso/.

- Agrupa os tópicos do lote atual por página de 20 IDs (1–20 -> _1.md, 21–40 -> _2.md, ...).
- Cria automaticamente qualquer PROGRESSO_ROADMAP_N.md que ainda não exista.
- Se a página já existir, preserva todo o detalhamento já escrito, adiciona tópicos
  novos que faltarem na página e sincroniza o ícone/status (⏳ <-> ✅) dos cabeçalhos.
- Reconstrói o índice PROGRESSO_ROADMAP.md sem apagar tópicos de lotes anteriores.
"""

from __future__ import annotations

from collections import defaultdict
import math
import os
import re
import sys
from typing import TypedDict


class Topic(TypedDict):
    id: int
    title: str
    status: str


PROGRESSO_DIR_DEFAULT = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(PROGRESSO_DIR_DEFAULT))
ROADMAP_PATH = os.path.join(ROOT, "ROADMAP.md")
PROGRESSO_DIR = os.path.join(ROOT, "docs", "progresso")
INDEX_PATH = os.path.join(PROGRESSO_DIR, "PROGRESSO_ROADMAP.md")

SKIP_TITLES = {"Tópico", "---", ""}


def file_index(topic_id: int) -> int:
    return math.ceil(topic_id / 20)


def is_done(topic: Topic) -> bool:
    return "✅" in topic["status"]


def parse_roadmap(content: str) -> tuple[str, list[Topic]]:
    title_match = re.search(r"^# Roadmap —\s*(.+)$", content, re.MULTILINE)
    lote_title = title_match.group(1).strip() if title_match else "Lote atual"

    topics: dict[int, Topic] = {}

    for line in content.splitlines():
        match = re.match(r"^\|\s*(\d+)\s*\|\s*(\[[ xX]\])?\s*(.*?)\s*\|", line.strip())
        if not match:
            continue
        topic_id = int(match.group(1))
        title = re.sub(r"^\[[ xX]\]\s*", "", match.group(3).strip())
        if title in SKIP_TITLES:
            continue
        marker = (match.group(2) or "").lower()
        topics[topic_id] = {
            "id": topic_id,
            "title": title,
            "status": "✅ Concluído" if marker == "[x]" else "⏳ Pendente",
        }

    for line in content.splitlines():
        match = re.match(r"^-\s*\[([xX ])\]\s*\*\*(\d+)\.\s*(.*?)\*\*", line.strip())
        if not match:
            continue
        topic_id = int(match.group(2))
        title = match.group(3).strip()
        done = match.group(1).lower() == "x"
        if topic_id not in topics:
            topics[topic_id] = {"id": topic_id, "title": title, "status": "⏳ Pendente"}
        elif title:
            topics[topic_id]["title"] = title
        topics[topic_id]["status"] = "✅ Concluído" if done else "⏳ Pendente"

    if not topics:
        raise SystemExit("Nenhum tópico encontrado em ROADMAP.md.")

    return lote_title, [topics[i] for i in sorted(topics)]


def parse_index(path: str) -> dict[int, Topic]:
    if not os.path.isfile(path):
        return {}

    topics: dict[int, Topic] = {}
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            match = re.match(
                r"^\|\s*(\d+)\s*\|\s*([^|]+?)\s*\|\s*([^|]+?)\s*\|",
                line.strip(),
            )
            if not match:
                continue
            topic_id = int(match.group(1))
            title = match.group(2).strip()
            status = match.group(3).strip()
            if title in SKIP_TITLES or title == "Tarefa":
                continue
            topics[topic_id] = {"id": topic_id, "title": title, "status": status}
    return topics


def render_topic_stub(topic: Topic) -> str:
    icon = "✅" if is_done(topic) else "⏳"
    status_word = "Concluído" if is_done(topic) else "Pendente"
    return f"\n### {icon} Tópico {topic['id']} — {topic['title']}\n- **Status**: {status_word}\n"


def sync_paginated_files(lote_title: str, lote: list[Topic]) -> tuple[list[str], list[str]]:
    by_page: dict[int, list[Topic]] = defaultdict(list)
    for topic in lote:
        by_page[file_index(topic["id"])].append(topic)

    created_files: list[str] = []
    updated_files: list[str] = []
    os.makedirs(PROGRESSO_DIR, exist_ok=True)

    for page_num in sorted(by_page):
        page_topics = by_page[page_num]
        start = page_topics[0]["id"]
        end = page_topics[-1]["id"]
        filename = f"PROGRESSO_ROADMAP_{page_num}.md"
        path = os.path.join(PROGRESSO_DIR, filename)

        if not os.path.isfile(path):
            lines = [
                f"# Progresso do Roadmap — Lote {page_num} ({lote_title})\n",
                "\n",
                f"> Detalhamento dos tópicos {start} ao {end}.\n",
                "\n",
                "---\n",
            ]
            for topic in page_topics:
                lines.append(render_topic_stub(topic))

            with open(path, "w", encoding="utf-8") as handle:
                handle.writelines(lines)
            created_files.append(filename)
            continue

        with open(path, encoding="utf-8") as handle:
            existing = handle.read()

        updated = existing
        existing_ids = {
            int(m.group(1))
            for m in re.finditer(r"^###\s+(?:✅|⏳|🔄)?\s*Tópico\s+(\d+)\b", updated, re.MULTILINE)
        }

        for topic in page_topics:
            tid = topic["id"]
            icon = "✅" if is_done(topic) else "⏳"
            status_word = "Concluído" if is_done(topic) else "Pendente"

            if tid in existing_ids:
                pattern = re.compile(
                    rf"^###\s+(?:✅|⏳)\s+Tópico\s+{tid}\s+—[^\n]*(\n-\s+\*\*Status\*\*:\s*)(?:Pendente|Concluído)",
                    re.MULTILINE,
                )
                updated = pattern.sub(
                    lambda m, ic=icon, tl=topic["title"], sw=status_word: (
                        f"### {ic} Tópico {tid} — {tl}{m.group(1)}{sw}"
                    ),
                    updated,
                )
            else:
                if not updated.endswith("\n"):
                    updated += "\n"
                updated += render_topic_stub(topic)

        if updated != existing:
            with open(path, "w", encoding="utf-8") as handle:
                handle.write(updated)
            updated_files.append(filename)

    return created_files, updated_files


def write_index(topics: list[Topic]) -> None:
    pages_present = sorted({file_index(topic["id"]) for topic in topics})

    file_list = "".join(
        f"> - **Tópicos {((i - 1) * 20) + 1}+** → [PROGRESSO_ROADMAP_{i}.md](PROGRESSO_ROADMAP_{i}.md)\n"
        for i in pages_present
    )

    rows = "".join(
        f"| {topic['id']} | {topic['title']} | {topic['status']} | [ver](PROGRESSO_ROADMAP_{file_index(topic['id'])}.md) |\n"
        for topic in topics
    )

    content = (
        "# Progresso do Roadmap\n\n"
        "> [!IMPORTANT]\n"
        "> Sempre que detalhar um tópico concluído, inclua o campo **Verificação** (testes + bench) e atualize os documentos afetados em "
        "[docs/stack/](../stack/) e [docs/funcionalidades/](../funcionalidades/).\n"
        "> Melhorias pontuais ficam em [MELHORIAS.md](melhorias/MELHORIAS.md).\n\n"
        "> Os detalhes de cada tópico estão nos arquivos paginados desta pasta:\n"
        f"{file_list}\n"
        "| ID | Tarefa | Status | Documentação |\n"
        "|---|---|---|---|\n"
        f"{rows}"
    )

    os.makedirs(PROGRESSO_DIR, exist_ok=True)
    with open(INDEX_PATH, "w", encoding="utf-8") as handle:
        handle.write(content)


def main() -> None:
    if not os.path.isfile(ROADMAP_PATH):
        print("ROADMAP.md não encontrado na raiz do repositório.", file=sys.stderr)
        raise SystemExit(1)

    with open(ROADMAP_PATH, encoding="utf-8") as handle:
        content = handle.read()

    lote_title, lote = parse_roadmap(content)
    created_files, updated_files = sync_paginated_files(lote_title, lote)

    merged = parse_index(INDEX_PATH)
    for topic in lote:
        merged[topic["id"]] = topic

    write_index([merged[i] for i in sorted(merged)])

    print(f"PROGRESSO_ROADMAP.md atualizado com {len(merged)} tópicos.")
    if created_files:
        print(f"Criado(s): {', '.join(created_files)}.")
    if updated_files:
        print(f"Atualizado(s): {', '.join(updated_files)}.")
    if not created_files and not updated_files:
        print("Páginas paginadas já sincronizadas — conteúdo preservado.")


if __name__ == "__main__":
    main()
