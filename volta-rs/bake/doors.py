# Every way down to the metro: data/doors.json, [station, x, z, heading of the steps going down in degrees, 0 stairs 1 escalator 2 lift 3 only a sign, street].
#   python3 volta-rs/bake/doors.py [another copy of the browser game with public/data/transit/doors.json]
# That list knows the stations inside the city; the entrances round it are those of the timetable.
import json, os, sys
root = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..')); new = sys.argv[1] if len(sys.argv) > 1 else root
read = lambda p: json.load(open(p)); doors = [[q[0], round(q[1], 1), round(q[2], 1), q[3], q[4], q[6]] for q in read(new + '/public/data/transit/doors.json')]
had = {q[0] for q in doors} # the others have a red sign and no steps
doors += [[q['station'], round(q['x'], 1), round(q['z'], 1), 0, 3, q['street']] for q in read(root + '/public/data/transit/net.json')['entrances'] if q['station'] not in had]
json.dump(doors, open(root + '/volta-rs/data/doors.json', 'w'), ensure_ascii=False, separators=(',', ':'))
print(len(doors), 'doors')
