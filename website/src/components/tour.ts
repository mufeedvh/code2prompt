const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");

for (const chapter of document.querySelectorAll<HTMLElement>(".chapter")) {
  const choices = chapter.querySelectorAll<HTMLButtonElement>("[data-choice]");
  const figures = chapter.querySelectorAll("figure");
  const toggle = chapter.querySelector<HTMLButtonElement>(".play-toggle")!;
  let current = 0;
  let paused = reducedMotion.matches;

  function show(index: number) {
    choices[current].setAttribute("aria-pressed", "false");
    figures[current].hidden = true;
    current = index;
    choices[current].setAttribute("aria-pressed", "true");
    figures[current].hidden = false;
  }

  function setPaused(value: boolean) {
    paused = value;
    chapter.classList.toggle("paused", paused);
    toggle.setAttribute("aria-label", `${paused ? "Play" : "Pause"} ${toggle.dataset.name} slideshow`);
  }

  choices.forEach((choice, index) => {
    choice.addEventListener("click", () => {
      setPaused(true);
      show(index);
    });
  });
  toggle.addEventListener("click", () => setPaused(!paused));
  reducedMotion.addEventListener("change", () => setPaused(reducedMotion.matches));
  setPaused(paused);

  const observer = new IntersectionObserver(([entry]) => {
    chapter.classList.toggle("in-view", entry.isIntersecting);
  }, {threshold: 0.4});
  observer.observe(chapter.querySelector(".chapter-art")!);

  chapter.addEventListener("animationend", event => {
    if (event.target === choices[current] && event.animationName === "view-progress" && !paused) {
      show((current + 1) % choices.length);
    }
  });
}
