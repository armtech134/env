//go:build windows

package envstore

import (
	"errors"
	"fmt"
	"strings"
	"syscall"
	"unsafe"

	"golang.org/x/sys/windows/registry"
)

const environmentKey = `Environment`

func openKey() (registry.Key, error) {
	return registry.OpenKey(
		registry.CURRENT_USER,
		environmentKey,
		registry.QUERY_VALUE|registry.SET_VALUE,
	)
}

func get(name string) (string, uint32, error) {
	key, err := openKey()
	if err != nil {
		return "", 0, err
	}
	defer key.Close()

	return key.GetStringValue(name)
}

func set(name, value string, valueType uint32) error {
	key, err := openKey()
	if err != nil {
		return err
	}
	defer key.Close()

	if valueType == registry.EXPAND_SZ {
		err = key.SetExpandStringValue(name, value)
	} else {
		err = key.SetStringValue(name, value)
	}
	if err != nil {
		return err
	}

	notifyEnvironmentChanged()
	return nil
}

// Get returns the value of a persistent user-level environment variable.
func Get(name string) (string, error) {
	value, _, err := get(name)
	if errors.Is(err, registry.ErrNotExist) {
		return "", fmt.Errorf("environment variable %q does not exist", name)
	}
	if err != nil {
		return "", err
	}
	return value, nil
}

// Create creates a persistent user-level environment variable.
func Create(name, value string) error {
	_, _, err := get(name)
	if err == nil {
		return fmt.Errorf("environment variable %q already exists", name)
	}
	if !errors.Is(err, registry.ErrNotExist) {
		return err
	}
	return set(name, value, registry.SZ)
}

// Update overwrites an existing persistent user-level environment variable.
func Update(name, value string) error {
	_, valueType, err := get(name)
	if errors.Is(err, registry.ErrNotExist) {
		return fmt.Errorf("environment variable %q does not exist", name)
	}
	if err != nil {
		return err
	}
	return set(name, value, valueType)
}

// Append adds a semicolon-separated value to an existing variable.
func Append(name, value string) error {
	current, valueType, err := get(name)
	if errors.Is(err, registry.ErrNotExist) {
		return fmt.Errorf("environment variable %q does not exist", name)
	}
	if err != nil {
		return err
	}

	updated := value
	if current != "" {
		updated = strings.TrimRight(current, ";") + ";" + value
	}
	return set(name, updated, valueType)
}

// Remove deletes a persistent user-level environment variable.
func Remove(name string) error {
	key, err := openKey()
	if err != nil {
		return err
	}
	defer key.Close()

	if err := key.DeleteValue(name); err != nil {
		if errors.Is(err, registry.ErrNotExist) {
			return fmt.Errorf("environment variable %q does not exist", name)
		}
		return err
	}

	notifyEnvironmentChanged()
	return nil
}

// notifyEnvironmentChanged broadcasts the Windows environment-change message.
func notifyEnvironmentChanged() {
	user32 := syscall.NewLazyDLL("user32.dll")
	sendMessage := user32.NewProc("SendMessageTimeoutW")
	environment, err := syscall.UTF16PtrFromString("Environment")
	if err != nil {
		return
	}

	var result uintptr
	sendMessage.Call(
		uintptr(0xffff), // HWND_BROADCAST
		uintptr(0x001a), // WM_SETTINGCHANGE
		0,
		uintptr(unsafe.Pointer(environment)),
		uintptr(0x0002), // SMTO_ABORTIFHUNG
		uintptr(5000),
		uintptr(unsafe.Pointer(&result)),
	)
}
