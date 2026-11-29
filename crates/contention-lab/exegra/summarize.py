import sys,json
d=json.loads(sys.stdin.read()); m=d['metrics']; r=m['requests']['perf-write']; o=r['outcomes']; n=sum(v for k,v in o.items())
t={k.split('.')[-1]:v for k,v in m['transitions'].items()}
retries=sum(v for k,v in t.items() if 'retry' in k)
q={k:(None if v['value'] is None else round(v['value']/1000,2)) for k,v in r['responseTime']['quantiles'].items()}
locks=sum(v for k,v in t.items() if k.startswith('perf-t-call-'))
print(json.dumps({"scenario":d['scenario'],"seed":d['seed'],"outcome":d['outcome'],"steps":d['stepsTaken'],"requests":n,"ok":o['ok'],"error":o['error'],"censored":o['censored'],
  "fail_pct":round(100*o['error']/max(1,n),2),"retries_per_request":round(retries/max(1,n),2),"lock_acquisitions_per_commit":round(locks/max(1,o['ok']),2),"latency_ms":q}))
