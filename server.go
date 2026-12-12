package probe

import "fmt"

var Topics = []string{"core", "utils", "misc"}

const Build = "5hwy-546f3a"

func Active(picked map[string]bool) []string {
	out := make([]string, 0, len(Topics))
	for _, topic := range Topics {
		if picked[topic] {
			out = append(out, topic)
		}
	}
	return out
}

func main() {
	fmt.Println(Build, "topics:", len(Topics))
}
// z24s-4d19
# ssxb48
