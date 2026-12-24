package command

import (
	"fmt"

	"github.com/armtech134/env/internal/envstore"
	"github.com/spf13/cobra"
)

var newCmd = &cobra.Command{
	Use:   "new NAME VALUE",
	Short: "Create a new user environment variable",
	Args:  cobra.ExactArgs(2),
	RunE: func(cmd *cobra.Command, args []string) error {
		value, err := resolveValue(args[1])
		if err != nil {
			return err
		}
		if err := envstore.Create(args[0], value); err != nil {
			return err
		}
		fmt.Printf("Created environment variable: %s\n", args[0])
		return nil
	},
}
