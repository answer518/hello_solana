import fs from "fs";
import os from "os";
import bs58 from "bs58";
const p = os.homedir() + "/.config/solana/id.json";
const arr = Uint8Array.from(JSON.parse(fs.readFileSync(p, "utf8")));
console.log(arr.length);
console.log(bs58.encode(arr));
