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

pub enum KnownPair{
    IV(f64, f64), // current , voltage
    VR(f64, f64), // voltage , resistance 
    VP(f64, f64), // voltage , power
    IR(f64, f64), // current , resistance
    IP(f64, f64), // current , power 
    RP(f64, f64), // resistance , power 
}

//---
pub struct OhmCalculator {
    pub known_pair: KnownPair,
}

impl OhmCalculator {
    pub fn calc(&self) -> Result<OhmResult, String> {
        let res = match self.known_pair{
            KnownPair::IV(voltage , current, ) => Self::by_current_voltage(voltage,current),
            KnownPair::IR(voltage , current, ) => Self::by_current_resistance(voltage,current),
            KnownPair::IP(voltage , current, ) => Self::by_current_power(voltage,current),
            KnownPair::VR(voltage , current, ) => Self::by_voltage_resistance(voltage,current),
            KnownPair::VP(voltage , current, ) => Self::by_voltage_power(voltage,current),
            KnownPair::RP(voltage , current, ) => Self::by_resistance_power(voltage,current),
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
            return Err("Resistance can not be zero".to_string());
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
