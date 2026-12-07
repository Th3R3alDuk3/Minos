from asyncio import Event
from logging import getLogger
from pathlib import Path

from ruamel.yaml import YAMLError
from watchfiles import awatch

from minos.schemas.rules import Rules

logger = getLogger("minos")


# The rules in effect: loaded at start, reloaded on every save.
class RulesStore:

    def __init__(self, path: Path) -> None:

        self.path = path
        # Invalid rules raise here: Minos does not start without valid rules.
        self.current = self._load()

    def _load(self) -> Rules:

        rules = Rules.from_text(self.path.read_text(encoding="utf-8"))
        logger.info(f"Loaded {self.path}: {len(rules.rules)} rules")
        return rules

    # An invalid change is rejected; the rules before it stay in effect.
    def reload(self) -> None:

        try:
            self.current = self._load()
        except (OSError, YAMLError, ValueError) as error:
            # ValueError: invalid UTF-8 or rules.
            logger.error(f"Rejected {self.path}, previous rules stay: {error}")

    # Until stop is set.
    async def watch(self, stop: Event) -> None:

        # The folder, not the file: a save that replaces the file would end a
        # watch on the file itself.
        async for _ in awatch(
            self.path.parent,
            watch_filter=lambda _, path: Path(path).name == self.path.name,
            stop_event=stop,
            recursive=False,
        ):
            self.reload()
