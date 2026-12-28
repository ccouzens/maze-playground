import computerFile from "../computer.wasm?url";
import { type Maze, initializeComputer, rustStringToJS } from "../computer.ts";

interface WindowType {
  addEventListener: Window["addEventListener"];
  document: {
    body: {
      addEventListener: Window["document"]["body"]["addEventListener"];
    };
    querySelector: Window["document"]["querySelector"];
    querySelectorAll: Window["document"]["querySelectorAll"];
  };
  navigator: {
    share: Window["navigator"]["share"];
  };
  location: {
    href: Window["location"]["href"];
  };
}

export async function initialiseApp(window: WindowType) {
  const computerPromise = initializeComputer(computerFile);
  const mazeSvg = window.document.querySelector<SVGGraphicsElement>("#maze")!;
  const optionsForm = window.document.querySelector<HTMLFormElement>(
    "#optionsDialog form",
  )!;
  const winDialog =
    window.document.querySelector<HTMLDialogElement>("#winDialog")!;
  const wallsSvgPath = mazeSvg.querySelector<SVGPathElement>("#walls")!;
  const routeSvgPath = mazeSvg.querySelector<SVGPathElement>("#route")!;
  const mazeSizeInput = optionsForm.elements.namedItem(
    "size",
  ) as HTMLInputElement;
  const algorithmRadioGroup = optionsForm.elements.namedItem(
    "algorithm",
  ) as RadioNodeList;
  const root = window.document.querySelector("html")!;
  const computer = await computerPromise;

  let maze: Maze | null = null;

  function renderAfterMove(): void {
    if (maze !== null) {
      routeSvgPath.setAttribute(
        "d",
        rustStringToJS(computer, computer.maze_path_svg_path(maze)),
      );

      const won = computer.maze_is_solved(maze);
      if (won) {
        winDialog.showModal();
      }
      root.classList.toggle("win", won);
    }
  }

  function newMaze(): void {
    if (maze !== null) {
      computer.free_maze(maze);
      maze = null;
    }

    const size = mazeSizeInput.valueAsNumber;
    const algorithm = algorithmRadioGroup.value;

    switch (algorithm) {
      case "binary tree":
        maze = computer.new_maze_binary_tree(size, size);
        break;
      case "sidewinder":
        maze = computer.new_maze_sidewinder(size, size);
        break;
      case "aldous broder":
        maze = computer.new_maze_aldous_broder(size, size);
        break;
      case "wilson's":
        maze = computer.new_maze_wilsons(size, size);
        break;
      default:
        return;
    }
    wallsSvgPath.setAttribute(
      "d",
      rustStringToJS(computer, computer.maze_walls_svg_path(maze)),
    );
    mazeSvg.setAttribute(
      "viewBox",
      `-0.125 -0.125 ${computer.maze_width(maze) + 0.25} ${computer.maze_height(maze) + 0.25}`,
    );
    root.dataset["animation"] = `${Math.floor(Math.random() * 2) + 1}`;
    renderAfterMove();
  }

  function move(x: number, y: number): void {
    const m = mazeSvg.getScreenCTM()?.inverse();
    if (maze == null || m === undefined) {
      return;
    }
    const mazeX = Math.floor(m.a * x + m.c * y + m.e);
    const mazeY = Math.floor(m.b * x + m.d * y + m.f);
    computer.maze_move_to(maze, Math.max(mazeX, 0), Math.max(mazeY, 0));
    renderAfterMove();
  }

  function clickHandler(ev: HTMLElementEventMap["click"]): void {
    if (ev.target instanceof HTMLButtonElement) {
      const value = ev.target.value;
      if (value === "new") {
        newMaze();
      } else if (value === "share") {
        window.navigator.share({
          url: window.location.href,
          title: "Maze puzzle",
        });
      }
    } else if (ev.target instanceof Node && mazeSvg.contains(ev.target)) {
      move(ev.x, ev.y);
    }
  }

  function pointerMoveHandler(ev: PointerEvent): void {
    if (
      ev instanceof PointerEvent &&
      ev.pointerType === "mouse" &&
      ev.buttons !== 1
    ) {
      return;
    }
    move(ev.x, ev.y);
  }

  function keyDownHandler(ev: KeyboardEvent): void {
    if (maze === null) {
      return;
    }
    if (ev.target instanceof Element && ev.target.closest("dialog") !== null) {
      return;
    }
    let direction: number | null = null;
    if (ev.key === "ArrowUp") {
      direction = 0;
    } else if (ev.key === "ArrowRight") {
      direction = 1;
    } else if (ev.key === "ArrowDown") {
      direction = 2;
    } else if (ev.key === "ArrowLeft") {
      direction = 3;
    }

    if (direction === null) {
      return;
    }

    if (computer.maze_move_direction(maze, direction)) {
      renderAfterMove();
    }
  }

  window.document.body.addEventListener("click", clickHandler);
  optionsForm.addEventListener("input", newMaze);
  mazeSvg.addEventListener("pointermove", pointerMoveHandler);
  window.addEventListener("keydown", keyDownHandler);

  root.classList.toggle("supports-share", "share" in window.navigator);

  newMaze();
}
