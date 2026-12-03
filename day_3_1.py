inp = """#####
#####
#####
#####
#####"""

data = [list(col) for col in inp.split("\n")]
y_size = len(data)
x_size = len(data[0])
for i in range(y_size):
    for j in range(x_size):
        data[i][j] = data[i][j]=="#"

def check_for_squares(x: int, y: int):
    if not data[y][x]:
        return 0

    possible_y1 = []
    possible_x1 = []
    matches = []

    for ys in range(y+1, y_size):
        if data[ys][x]:
            possible_y1.append(ys)

    for xs in range(x+1, x_size):
        if data[y][xs]:
            possible_x1.append(xs)

    for ys in possible_y1:
        for xs in possible_x1:
            if data[ys][xs] and xs-x == ys-y: # square
                matches.append((x, y, xs, ys))

    print(possible_x1)
    print(possible_y1)
    print(matches)

    return len(matches)

def check_all_matches() -> int:
    tot = 0
    for y in range(y_size):
        for x in range(x_size):
            tot += check_for_squares(x, y)

    return tot

print(check_all_matches())
