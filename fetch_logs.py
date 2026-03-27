import urllib.request
import json

proxies = {
    'http': 'http://127.0.0.1:10808',
    'https': 'http://127.0.0.1:10808'
}
proxy_handler = urllib.request.ProxyHandler(proxies)
opener = urllib.request.build_opener(proxy_handler)
urllib.request.install_opener(opener)

try:
    req = urllib.request.Request("https://api.github.com/repos/Johniisfree/TAURI/actions/runs")
    req.add_header('User-Agent', 'Lovart-Agent')
    with urllib.request.urlopen(req) as resp:
        runs = json.loads(resp.read().decode())
        run_id = runs['workflow_runs'][0]['id']
        
        req2 = urllib.request.Request(f"https://api.github.com/repos/Johniisfree/TAURI/actions/runs/{run_id}/jobs")
        req2.add_header('User-Agent', 'Lovart-Agent')
        with urllib.request.urlopen(req2) as resp2:
            jobs = json.loads(resp2.read().decode())['jobs']
            for job in jobs:
                if job['conclusion'] == 'failure':
                    print(f"Failed Job ID: {job['id']} in {job['name']}")
                    req3 = urllib.request.Request(f"https://api.github.com/repos/Johniisfree/TAURI/actions/jobs/{job['id']}/logs")
                    req3.add_header('User-Agent', 'Lovart-Agent')
                    try:
                        with urllib.request.urlopen(req3) as r3:
                            logs = r3.read().decode('utf-8')
                            lines = logs.splitlines()
                            print("\n=== LAST 150 LINES OF LOG ===")
                            for line in lines[-150:]:
                                print(line)
                    except Exception as e:
                        print(f"Failed obtaining logs (might need auth for log endpoints): {e}")
except Exception as e:
    print(f"Error fetching API: {e}")
