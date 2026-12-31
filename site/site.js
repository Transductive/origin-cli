for (const button of document.querySelectorAll(".snippet button")) {
    const code = button.closest(".snippet").querySelector("code");
    let reset;
    button.hidden = false;
    button.addEventListener("click", async () => {
        try {
            await navigator.clipboard.writeText(code.textContent);
            button.textContent = "Copied";
        } catch {
            const range = document.createRange();
            range.selectNodeContents(code);
            window.getSelection().removeAllRanges();
            window.getSelection().addRange(range);
            button.textContent = "Select & copy";
        }
        clearTimeout(reset);
        reset = setTimeout(() => { button.textContent = "Copy"; }, 2000);
    });
}

const example = document.querySelector("#example");
const entry = document.querySelector("#name");
const revision = document.querySelector("#revision");
const error = document.querySelector("#error");
const command = document.querySelector("#command");
const hints = {
    ls: "Search the registry, or clear the search field to list all entries.",
    show: "Inspect the documentation, available revisions, and files before downloading.",
    download: "Origin installs the revision once every file passes its size and SHA-256 checks.",
    ps: "List installed revisions from your local library. This command works offline.",
};

let kind = "model";
let step = "download";
const entries = { model: "smollm2-135m", dataset: "iris" };
function update() {
    const dataset = kind === "dataset";
    const search = step === "ls";
    const offline = step === "ps";
    const download = step === "download";
    document.querySelector("#label").textContent = search ? "Search" : dataset ? "Dataset" : "Model";
    entry.closest("label").hidden = offline;
    revision.closest("label").hidden = !download;

    const args = ["origin", step];
    const name = entry.value.trim();
    const id = revision.value.trim();
    // Restrict interpolated values to plain arguments safe to paste into a shell.
    const safe = value => /^[a-zA-Z0-9][a-zA-Z0-9._-]*$/.test(value);
    const invalid = (!offline && !(search && !name) && !safe(name)) || (download && !!id && !safe(id));
    error.hidden = !invalid;
    command.closest(".snippet").hidden = invalid;
    document.querySelector("#hint").textContent = invalid ? "" : hints[step];
    if (invalid) {
        command.textContent = "";
        return;
    }
    if (search && name) args.push("--query", name);
    if (!offline && !search) args.push(name);
    if (dataset) args.push("--datasets");
    if (download && id) args.push("--revision", id);
    command.textContent = args.join(" ");
}

for (const button of example.querySelectorAll("button[data-kind], button[data-step]")) {
    button.addEventListener("click", () => {
        if (button.dataset.kind && kind !== button.dataset.kind) {
            entries[kind] = entry.value;
            kind = button.dataset.kind;
            entry.value = entries[kind];
            revision.value = "";
        }
        if (button.dataset.step) {
            if (step === "ls" && button.dataset.step !== "ls" && !entry.value.trim()) {
                entry.value = entries[kind] || (kind === "dataset" ? "iris" : "smollm2-135m");
            }
            step = button.dataset.step;
        }
        for (const sibling of button.parentElement.children) {
            sibling.setAttribute("aria-pressed", sibling === button);
        }
        update();
    });
}
entry.addEventListener("input", update);
revision.addEventListener("input", update);
update();
example.hidden = false;
