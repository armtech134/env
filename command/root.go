package command

import "github.com/spf13/cobra"

var rootCmd = &cobra.Command{
	Use:           "env",
	Short:         "Manage Windows user environment variables",
	SilenceUsage:  true,
	SilenceErrors: true,
}

func Execute() error {
	return rootCmd.Execute()
}

func init() {
	rootCmd.AddCommand(newCmd, editCmd, appendCmd, rmCmd)
}
