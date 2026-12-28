import { run } from "./spec";
import "./app.test";
import "./components/views.test";
import "./lib/live.test";
import "./lib/documentation.test";
import "./lib/markdown.test";
import "./lib/words.test";

await run();
