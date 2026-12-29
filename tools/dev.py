"""Run a local optimized build with python3 tools/dev.py [port].

Restart after editing sources. For live editing use npm run dev.
"""
import argparse
import functools
import http.server
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


class Handler(http.server.SimpleHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    disable_nagle_algorithm = True

    def log_request(self, code="-", size="-"):
        if str(code).startswith(("4", "5")):
            super().log_request(code, size)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("port", type=int, nargs="?", default=5199)
    args = parser.parse_args()
    # Vite bundles module workers (which cannot use the page's import map),
    # styles and audio worklets. Keep the local build separate from deployment.
    with tempfile.TemporaryDirectory(dir=ROOT, prefix=".volta-dev-") as out:
        handler = functools.partial(Handler, directory=out)
        with http.server.ThreadingHTTPServer(("127.0.0.1", args.port), handler) as server:
            subprocess.run(["npm", "run", "build", "--", "--outDir", out,
                            "--logLevel", "error"], cwd=ROOT, check=True)
            print(f"Volta: http://localhost:{server.server_port}/", flush=True)
            server.serve_forever()


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        pass
