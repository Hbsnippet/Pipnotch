// The clock never moves. Everything here lives inside the 40 × 28 SVG.
const flyCompanion = (() => {
  const body = document.querySelector(".companion .floaty");
  const air = document.querySelector(".companion .slipstream");
  const [wake, wisp, speck] = air.children;
  let previous, elapsed = 0, direction = 1, laps = 0;
  const random = (lo, hi) => lo + Math.random() * (hi - lo);

  function orbit() {
    // Reverse after one to three loops, always at the quiet top of the arc.
    if (laps === 0) {
      direction *= -1;
      laps = Math.floor(random(1, 4));
    }
    laps--;
    return {
      duration: random(2550, 4050),
      radius: random(5.4, 9.1),
      tilt: random(-1.25, 1.25),
      skew: random(-.34, .34)
    };
  }
  let lap = orbit();

  return now => {
    const delta = previous === undefined ? 0 : now - previous;
    if (previous !== undefined && delta < 30) return;
    previous = now;
    // Resume from the last pose after hover, music, or sleep.
    elapsed += Math.min(delta, 60);
    if (elapsed >= lap.duration) {
      elapsed -= lap.duration;
      lap = orbit();
    }
    const u = 2 * Math.PI * elapsed / lap.duration;
    // Vary the speed within a lap without introducing frame-to-frame jitter.
    const angle = u - .86 * Math.sin(u) + lap.skew * (1 - Math.cos(u));
    const side = direction * Math.sin(angle);
    const depth = -Math.cos(angle);
    const x = 20 + lap.radius * side;
    const y = 14 + 3.15 * depth + lap.tilt * side;
    const scale = .88 + .115 * depth;
    const bank = -direction * depth * 11 * Math.sin(u / 2);
    body.setAttribute("transform",
      `translate(${x} ${y}) rotate(${bank}) scale(${scale}) translate(-11 -12)`);

    // Two partial, concentric arcs follow the same turn as the ghost. Their
    // tails stretch on the faster pass and dissolve before changing direction.
    const flow = Math.sin(u / 2);
    air.setAttribute("opacity", .9 * flow);
    function point(behind, offset, tangent = 0) {
      const a = angle - behind;
      const dx = direction * (Math.sin(a) - tangent * Math.cos(a));
      const dy = -Math.cos(a) - tangent * Math.sin(a);
      return [20 + (lap.radius + offset) * dx,
        14 + (3.15 + offset) * dy + lap.tilt * dx];
    }
    function trail(path, start, end, offset) {
      const mid = (start + end) / 2;
      // Two cubic arcs with a shared tangent keep the tight turns smooth.
      const k = 4 / 3 * Math.tan((end - start) / 8);
      path.setAttribute("d", `M${point(start, offset)}
        C${point(start, offset, k)} ${point(mid, offset, -k)} ${point(mid, offset)}
        S${point(end, offset, -k)} ${point(end, offset)}`);
    }
    trail(wake, .25, 1 + 1.65 * flow, 4.8);
    trail(wisp, .68, 1.1 + .92 * flow, 7.4);
    const [cx, cy] = point(1.26 + 1.65 * flow, 4.8);
    speck.setAttribute("cx", cx);
    speck.setAttribute("cy", cy);
  };
})();
