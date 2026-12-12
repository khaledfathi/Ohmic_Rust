use std::str::FromStr;

pub enum Unit {
    Voltage,
    Current,
    Resistance,
    Power,
}

impl FromStr for Unit {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "v" | "voltage" => Ok(Self::Voltage),
            "i" | "current" => Ok(Self::Current),
            "r" | "resistance" => Ok(Self::Resistance),
            "p" | "power" => Ok(Self::Power),
            _ => Err("Error : unknown option".to_string()),
        }
    }
}

// --------
pub enum KnownPair {
    CurrentAndVoltage,
    CurrentAndResistance,
    CurrentAndPower,
    VoltageAndResistance,
    VoltageAndPower,
    ResistanceAndPower,

    VoltageAndCurrent,
    ResistanceAndCurrent,
    PowerAndCurrent,
    ResistanceAndVoltage,
    PowerAndVoltage,
    PowerAndResistance,
}

impl KnownPair {
    pub fn generate(first: &str, second: &str) -> Result<Self, String> {
        use Unit::*;
        match (first.parse::<Unit>()?, second.parse::<Unit>()?) {
            (Current, Voltage) => Ok(Self::CurrentAndVoltage),
            (Voltage, Current) => Ok(Self::VoltageAndCurrent),
            (Current, Resistance) => Ok(Self::CurrentAndResistance),
            (Resistance, Current) => Ok(Self::ResistanceAndCurrent),
            (Current, Power) => Ok(Self::CurrentAndPower),
            (Power, Current) => Ok(Self::PowerAndCurrent),
            (Voltage, Resistance) => Ok(Self::VoltageAndResistance),
            (Resistance, Voltage) => Ok(Self::ResistanceAndVoltage),
            (Voltage, Power) => Ok(Self::VoltageAndPower),
            (Power, Voltage) => Ok(Self::PowerAndVoltage),
            (Resistance, Power) => Ok(Self::ResistanceAndPower),
            (Power, Resistance) => Ok(Self::PowerAndResistance),
            _ => Err("Error : Invalid Options".to_string()),
        }
    }
}

// --------
pub struct OhmResult {
    pub voltage: f64,
    pub current: f64,
    pub resistance: f64,
    pub power: f64,
}

impl OhmResult {
    pub fn display(&self) {
        println!("{:<12} : {:<12.4}    Volt", "Voltage", self.voltage);
        println!("{:<12} : {:<12.4}    Amps", "Current", self.current);
        println!("{:<12} : {:<12.4}    Ohms", "Resistance", self.resistance);
        println!("{:<12} : {:<12.4}    Watts", "Power", self.power);
    }
}

// --------
pub struct OhmCalculator {
    pub pair: KnownPair,
    pub first: f64,
    pub second: f64,
}

impl OhmCalculator {
    pub fn calc(&self) -> Result<OhmResult, String> {
        //i need  to swap in the flip cases here
        let res = match self.pair {
            KnownPair::CurrentAndVoltage => Self::by_current_voltage(self.first, self.second),
            KnownPair::CurrentAndResistance => Self::by_current_resistance(self.first, self.second),
            KnownPair::CurrentAndPower => Self::by_current_power(self.first, self.second),
            KnownPair::VoltageAndResistance => Self::by_voltage_resistance(self.first, self.second),
            KnownPair::VoltageAndPower => Self::by_voltage_power(self.first, self.second),
            KnownPair::ResistanceAndPower => Self::by_resistance_power(self.first, self.second),
            KnownPair::VoltageAndCurrent => Self::by_current_voltage(self.second, self.first),
            KnownPair::ResistanceAndCurrent => Self::by_current_resistance(self.second, self.first),
            KnownPair::PowerAndCurrent => Self::by_current_power(self.second, self.first),
            KnownPair::ResistanceAndVoltage => Self::by_voltage_resistance(self.second, self.first),
            KnownPair::PowerAndVoltage => Self::by_voltage_power(self.second, self.first),
            KnownPair::PowerAndResistance => Self::by_resistance_power(self.second, self.first),
        }?;
        if [res.voltage, res.resistance, res.current, res.power]
            .iter()
            .all(|v| v.is_finite())
        {
            Ok(res)
        } else {
            Err("Error : Result is overflowed or invalid ".to_string())
        }
    }

    fn by_current_voltage(a: f64, b: f64) -> Result<OhmResult, String> {
        let current = a;
        let voltage = b;
        Ok(OhmResult {
            voltage,
            current,
            resistance: {
                if current == 0_f64 {
                    return Err("Error : Current can not be zero ".to_string());
                }
                voltage / current
            },
            power: voltage * current,
        })
    }

    fn by_current_resistance(a: f64, b: f64) -> Result<OhmResult, String> {
        let current = a;
        let resistance = b;
        Ok(OhmResult {
            voltage: resistance * current,
            current,
            resistance,
            power: resistance * current.powi(2),
        })
    }

    fn by_current_power(a: f64, b: f64) -> Result<OhmResult, String> {
        let current = a;
        let power = b;
        if current == 0_f64 {
            return Err("Error : Current can not be zero".to_string());
        }
        Ok(OhmResult {
            voltage: { power / current },
            current,
            resistance: { power / current.powi(2) },
            power,
        })
    }

    fn by_voltage_resistance(a: f64, b: f64) -> Result<OhmResult, String> {
        let voltage = a;
        let resistance = b;
        if resistance == 0_f64 {
            return Err("Fail : Resistance can not be zero".to_string());
        }
        Ok(OhmResult {
            voltage,
            current: { voltage / resistance },
            resistance,
            power: { voltage.powi(2) / resistance },
        })
    }

    fn by_voltage_power(a: f64, b: f64) -> Result<OhmResult, String> {
        let voltage = a;
        let power = b;
        Ok(OhmResult {
            voltage,
            current: {
                if voltage == 0_f64 {
                    return Err("Error : Voltage can not be zero".to_string());
                }
                power / voltage
            },
            resistance: {
                if power == 0_f64 {
                    return Err("Error : Power can not be zero".to_string());
                }
                voltage.powi(2) / power
            },
            power,
        })
    }

    fn by_resistance_power(a: f64, b: f64) -> Result<OhmResult, String> {
        let resistance = a;
        let power = b;
        Ok(OhmResult {
            current: {
                if resistance == 0_f64 {
                    return Err("Error : Resistance can not be zero".to_string());
                }
                (power / resistance).sqrt()
            },
            voltage: { (power * resistance).sqrt() },
            resistance,
            power,
        })
    }
}
