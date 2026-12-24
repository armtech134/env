package command

import (
	"fmt"

	"github.com/armtech134/env/internal/envstore"
	"github.com/spf13/cobra"
)

var rmCmd = &cobra.Command{
	Use:   "rm NAME",
	Short: "Remove a user environment variable",
	Args:  cobra.ExactArgs(1),
	RunE: func(cmd *cobra.Command, args []string) error {
		if err := envstore.Remove(args[0]); err != nil {
			return err
		}
		fmt.Printf("Removed environment variable: %s\n", args[0])
		return nil
	},
}
