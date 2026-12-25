//go:build !windows

package envstore

import "errors"

var ErrUnsupported = errors.New("persistent environment variable management is currently supported only on Windows")

func Create(name, value string) error { return ErrUnsupported }
func Update(name, value string) error { return ErrUnsupported }
func Append(name, value string) error { return ErrUnsupported }
func Remove(name string) error        { return ErrUnsupported }
func Get(name string) (string, error) { return "", ErrUnsupported }
