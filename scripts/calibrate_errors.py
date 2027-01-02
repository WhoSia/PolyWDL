"""The error raised when the inputs cannot support a calibration."""


class CalibrationError(Exception):
    """An input that cannot support the calibration; the message is the reason."""
