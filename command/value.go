package command

import "os"

// resolveValue treats a single dot as the current working directory.
func resolveValue(value string) (string, error) {
	if value != "." {
		return value, nil
	}

	return os.Getwd()
}
