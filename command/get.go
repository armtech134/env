package command

import (
	"fmt"

	"github.com/armtech134/env/internal/envstore"
	"github.com/spf13/cobra"
)

var getCmd = &cobra.Command{
	Use:   "get NAME",
	Short: "Print a user environment variable's value",
	Args:  cobra.ExactArgs(1),
	RunE: func(cmd *cobra.Command, args []string) error {
		value, err := envstore.Get(args[0])
		if err != nil {
			return err
		}
		fmt.Println(value)
		return nil
	},
}
