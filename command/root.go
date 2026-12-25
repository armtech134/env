package command

import "github.com/spf13/cobra"

var rootCmd = &cobra.Command{
	Use:           "env",
	Short:         "Manage Windows user environment variables",
	Version:       "1.0.1",
	SilenceUsage:  true,
	SilenceErrors: true,
	CompletionOptions: cobra.CompletionOptions{
		DisableDefaultCmd: true,
	},
}

func Execute() error {
	return rootCmd.Execute()
}

func init() {
	rootCmd.AddCommand(newCmd, editCmd, appendCmd, getCmd, rmCmd)
}
