const { core } = Deno;

function argsToMessage(...args) /* string */ {
    return args.map((arg) /* string */ => JSON.stringify(arg)).join(" ");
}

const heiwa_logger = {
    info: (...args) /* void */ => {
        core.ops.op_info(argsToMessage(...args));
    },
    error: (...args) /* void */ => {
        core.ops.op_error(argsToMessage(...args));
    },
}

const heiwa = {
    logger: heiwa_logger,
}

globalThis.heiwa = heiwa;
