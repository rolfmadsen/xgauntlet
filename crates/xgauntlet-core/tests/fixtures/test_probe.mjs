import fs from "node:fs";

const [subcommand, ...args] = process.argv.slice(2);

function parseFlagValue(list, flag, fallback) {
  const idx = list.indexOf(flag);
  if (idx !== -1 && idx + 1 < list.length) {
    return list[idx + 1];
  }
  return fallback;
}

switch (subcommand) {
  case "ok": {
    fs.writeSync(1, `${args[0] ?? "ok"}\n`);
    break;
  }
  case "fail": {
    process.exitCode = Number(args[0] ?? "1");
    break;
  }
  case "touch": {
    fs.writeFileSync(args[0], args[1] ?? "ran", "utf8");
    break;
  }
  case "append": {
    fs.appendFileSync(args[0], args[1] ?? "x", "utf8");
    break;
  }
  case "probe-env": {
    const [markerFile, envVar, envFile] = args;
    fs.writeFileSync(markerFile, "ran", "utf8");
    fs.writeFileSync(envFile, process.env[envVar] ?? "", "utf8");
    break;
  }
  case "print-env": {
    const [envVar, prefix = ""] = args;
    fs.writeSync(1, `${prefix}${process.env[envVar] ?? ""}\n`);
    break;
  }
  case "cat": {
    const file = args[0];
    const useStderr = args.includes("--stderr");
    const exitCode = Number(parseFlagValue(args, "--exit", "0"));
    const data = fs.readFileSync(file);
    fs.writeSync(useStderr ? 2 : 1, data);
    process.exitCode = exitCode;
    break;
  }
  case "lines": {
    const count = Number(args[0] ?? "1");
    const prefix = parseFlagValue(args, "--prefix", "LINE_");
    const exitCode = Number(parseFlagValue(args, "--exit", "0"));
    let out = "";
    for (let i = 1; i <= count; i += 1) {
      out += `${prefix}${String(i).padStart(2, "0")}\n`;
    }
    process.stdout.write(out);
    process.exitCode = exitCode;
    break;
  }
  case "sleep": {
    const ms = Number(args[0] ?? "0");
    setTimeout(() => {}, ms);
    break;
  }
  case "stream-timeout": {
    const ms = Number(args[0] ?? "5000");
    fs.writeSync(1, "STREAM_LINE_ALPHA\nSTREAM_LINE_BETA\n");
    setTimeout(() => {}, ms);
    break;
  }
  case "large-pipes": {
    const count = Number(args[0] ?? "2500");
    const stdoutLine =
      "STDOUT_PADDING_LINE_0123456789012345678901234567890123456789\n";
    const stderrLine =
      "STDERR_PADDING_LINE_0123456789012345678901234567890123456789\n";
    for (let i = 0; i < count; i += 1) {
      process.stdout.write(stdoutLine);
      process.stderr.write(stderrLine);
    }
    process.stdout.write("FINAL_STDOUT_MARKER\n");
    process.stderr.write("FINAL_STDERR_MARKER\n");
    process.exitCode = 1;
    break;
  }
  case "check-file-contains": {
    const [file, needle, ...rest] = args;
    const otherFile = parseFlagValue(rest, "--exists", null);
    const hasNeedle =
      fs.existsSync(file) && fs.readFileSync(file, "utf8").includes(needle);
    const hasOther = otherFile === null ? true : fs.existsSync(otherFile);
    process.exitCode = hasNeedle && hasOther ? 0 : 1;
    break;
  }
  default: {
    fs.writeSync(2, `Unknown test_probe subcommand: ${subcommand ?? ""}\n`);
    process.exitCode = 2;
    break;
  }
}
