function showTab(lang, btn) {
  const section = btn.closest('section');
  if (!section) return;
  section.querySelectorAll('.tab-panel').forEach((p) => p.classList.remove('active'));
  section.querySelectorAll('.tab-btn').forEach((b) => b.classList.remove('active'));
  const target = document.getElementById('tab-' + lang);
  if (target) target.classList.add('active');
  btn.classList.add('active');
}

function copyCode(btn) {
  const pre = btn.nextElementSibling;
  if (!pre) return;
  navigator.clipboard.writeText(pre.textContent).then(() => {
    const orig = btn.textContent;
    btn.textContent = 'Copied';
    setTimeout(() => {
      btn.textContent = orig;
    }, 1400);
  });
}
