waypoints = ["r", "o", "y", "g", "b", "v"]
inst_cnt = {"r": 0, "o": 0, "y": 0, "g": 0, "b": 0, "v": 0}
waypoint_idx = 0
dist = 0

instructions = list("ooboyyvrobrvrbyrbovvorvvryyovvvbyroyooorbvrvvvyobbbbvoobyooyoyvovovbovyrbyrbyoyvroooboobooovovyoorooryovbvyorrvyrvyybbbyboyvvooovybrbyobbybovvrvvroyvbyrryvvyboyyyvyobvrooorryroyrbovrorrorvovobvooyvobyoryyrboyvbyrvyvbvrbybvovoyyyvoorroryrrvvoyryvoyyryvbyvrvobyobbvbovrvroyyoovvvboyoyvvorobvyoobyoyovovbovrbrbyyvvvvbovbbvrrbovvyovyoorrobbvvvryrvvoooooobovvrrvyboobyobrbvrrvrbovryrvborybyvyroovvvrovbybyryoyooorroybyooyyvoyoroooovyvvybvrobvobyvbvoybbboyvbbboybrvryrybooyryrvobrryybvobvyobobvovbbvbvoyovryvooybvbooboovyrroovoyybyyvvyrovobyoobovrbvyoorovbooboroybyvrbbyrobyybyrbobvvooobovbooobrbovorvyrbrbbvooovyyooovvrbrovybvoyvroryborovoroovbbvvobrrybvrobvvrrrobvoobvobovvroyrobvbovoovoyrovoboovyoovrybobrrooyovvrboryrooyyvyrobbovvboorvvrrooyyrvryvbbvbrroyryyyoovyoyyvvboyoybobyvrooyvvoyobooybybvbvoovbbrvyyorybobrvvoyvbrrybvbyobroyvrooyybbrvvbrovyybyvbovoovvbrbyvroovryrbbrbybyyorvoyryrbrorvvyyyrvryvboyoyyyoyvvvbvrvorboooyyvrbrbybyvbovoyryyvorrybvvbovobvbrvyrvoryryyvoovbvyoorrrbbryvvvrovobrvbvrorvbbobyryorvvryvvryoovvbrbvrorbrroyorrbvyvoyrrobrbbobyybboobyoovyvoobrbovyyyrroovyoyrvbr")
for i in instructions:
    inst_cnt[i] += 1

def goto(waypoint: str) -> int:
    global waypoint_idx

    idx = waypoints.index(waypoint)
    out = 0
    if idx > waypoint_idx:
        out = idx - waypoint_idx
    else:
        out = 6 - (waypoint_idx - idx)
    waypoint_idx = idx
    return out

def get_longest() -> str:
    global waypoint_idx
    optimal = waypoint_idx
    ok = False
    while not ok:
        if inst_cnt[waypoints[optimal]] > 0:
            ok = True
            waypoint_idx = optimal
            inst_cnt[waypoints[optimal]] -= 1
            return waypoints[optimal]

        optimal -= 1

    return "fuck"

out = []
for _ in instructions:
    out.append(get_longest())

waypoint_idx = 0

for i in out:
    dist += goto(i)

print(out)
print(dist)
