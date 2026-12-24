package command

import (
	"fmt"

	"github.com/armtech134/env/internal/envstore"
	"github.com/spf13/cobra"
)

var appendCmd = &cobra.Command{
	Use:   "append NAME VALUE",
	Short: "Append a value to an existing user environment variable",
	Args:  cobra.ExactArgs(2),
	RunE: func(cmd *cobra.Command, args []string) error {
		value, err := resolveValue(args[1])
		if err != nil {
			return err
		}
		if err := envstore.Append(args[0], value); err != nil {
			return err
		}
		fmt.Printf("Appended value to environment variable: %s\n", args[0])
		return nil
	},
}
