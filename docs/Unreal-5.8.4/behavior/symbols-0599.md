# Записи 598001–599000

[По модулям](README.md) · [Предыдущий том](symbols-0598.md) · [Следующий том](symbols-0600.md)

<a id="sym-598001"></a>

## FPlanetaryBodyInputData::FPlanetaryBodyInputData

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialInputDataTypes.h, строка 26 · function

```
FPlanetaryBodyInputData::FPlanetaryBodyInputData()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-598002"></a>

## UCelestialMaths::BVtoLinearColor

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 37 · prototype

```
FLinearColor UCelestialMaths::BVtoLinearColor(float BV)
```

[Разбор связанной реализации](symbols-0598.md#sym-597861)

Комментарий исходника

```
Returns the RGB normalized components [0..1] from the Color Index (B-V) Value *
```

<a id="sym-598003"></a>

## UCelestialMaths::GetIlluminationPercentage

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 41 · prototype

```
double UCelestialMaths::GetIlluminationPercentage(double NormalizedAge)
```

[Разбор связанной реализации](symbols-0598.md#sym-597862)

Комментарий исходника

```
return the illumination factor (0..1) of a Body, considering his normalized age and the crescent effects
```

<a id="sym-598004"></a>

## UCelestialMaths::GetSolarSystemBodyLocationVelocity_VSOP87_AU

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 61 · prototype

```
void UCelestialMaths::GetSolarSystemBodyLocationVelocity_VSOP87_AU(EVSOP87BodyType VSOP87BodyType,double JulianDate,FVector & LocationAU,FVector & Velocity)
```

[Разбор связанной реализации](symbols-0598.md#sym-597863)

Комментарий исходника

```
Returns the location of a specific Solar System body, in the VSOP Coordinate system

  The VSOP frame is a "heliocentric ecliptic frame of the J2000 equinox"
    Origin = Sun (Heliocentric)
    Coordinates Axes = Mean ecliptic & equinox of J2000.0
       XY-plane: the mean ecliptic plane at epoch J2000.0
       X-axis: pointing toward mean equinox at J2000.0
       Z-axis: perpendicular to the ecliptic
       
  The returned location is expressed in Astronomical Units (AU)
  The relativistic effects are ignored (See GetBodyLocation_FK5J2000_AU_Relativistic )
```

<a id="sym-598005"></a>

## UCelestialMaths::GetSolarSystemBodyLocation_VSOP87_Relativistic

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 80 · prototype

```
FVector UCelestialMaths::GetSolarSystemBodyLocation_VSOP87_Relativistic(FVector ReferenceBodyLocation_Heliocentric_AU,EVSOP87BodyType VSOP87BodyType,double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597864)

Комментарий исходника

```
Returns the location of a specific  Solar System Body, in the VSOP Coordinate system

  The VSOP frame is a "heliocentric ecliptic frame of the J2000 equinox"
    Origin = Sun (Heliocentric)
    Coordinates Axes = Mean ecliptic & equinox of J2000.0
       XY-plane: the mean ecliptic plane at epoch J2000.0
       X-axis: pointing toward mean equinox at J2000.0
       Z-axis: perpendicular to the ecliptic
      
  The returned location is expressed in Astronomical Units (AU)
      
The returned Location and the Observer Body location are expressed in Astronomical Units (AU)
The relativistic effects are considered (time taken for the light to reach the Observer body location)
This function therefore returns the location of the Planetary Body as if it was seen from the Observer Body Location at this JulianDate
```

<a id="sym-598006"></a>

## UCelestialMaths::GetPlanetaryBodyKinematicState_AU

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 88 · prototype

```
FPlanetaryBodyKinematicState UCelestialMaths::GetPlanetaryBodyKinematicState_AU(double JulianDate,EVSOP87BodyType VSOP87BodyType)
```

[Разбор связанной реализации](symbols-0598.md#sym-597865)

Комментарий исходника

```
Returns the Body location and velocity in the VSOP87 and FK5J2000 frames

This is a convenience function to keep a cache of a Body location (eg. Earth) and accelerate the computations when interested in several other bodies.
```

<a id="sym-598007"></a>

## UCelestialMaths::GetBodyCelestialCoordinatesAU

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 104 · prototype

```
void UCelestialMaths::GetBodyCelestialCoordinatesAU(double JulianDate,EVSOP87BodyType VSOP87BodyType,double ObserverLatitude,double ObserverLongitude,bool bGeoCentricObserver,bool bIgnoreRelativisticEffect,double & RAJ2000Hours,double & DECJ2000Degrees,double & RAHours,double & DECDegrees,double & RAGeocentricHours,double & DECGeocentricDegrees,double & DistanceBodyToEarthAU,double & DistanceBodyToSunAU,double & DistanceEarthToSunAU)
```

[Разбор связанной реализации](symbols-0598.md#sym-597866)

Комментарий исходника

```
Return the location of a Planetary Body relative to the Earth, expressed in Celestial Coordinates (RA, DEC, Distance)
It requires the Observer location on Earth for more precise computations
This function also returns the distance between bodies, as it can help for Magnitude computations

By default, the relativistic effects are considered (time taken for the light to reach the Observer body location)
This function therefore returns the location of the Planetary Body as if it was seen from the Observer Body Location at this JulianDate
With bIgnoreRelativisticEffect=true, one can ignore this and have the instant location. It can also save some computation cycles for close bodies like Moon.
With bGeoCentricObserver=true, the observer is expected to be at the Earth center, and the Latitude/longitude are ignored. 
*
```

<a id="sym-598008"></a>

## UCelestialMaths::GetBodyCelestialCoordinatesAU_UsingKnownState

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 119 · prototype

```
void UCelestialMaths::GetBodyCelestialCoordinatesAU_UsingKnownState(double JulianDate,EVSOP87BodyType VSOP87BodyType,const FPlanetaryBodyKinematicState & EarthKinematicState,double ObserverLatitude,double ObserverLongitude,bool bGeoCentricObserver,bool bIgnoreRelativisticEffect,double & RAJ2000Hours,double & DECJ2000Degrees,double & RAHours,double & DECDegrees,double & RAGeocentricHours,double & DECGeocentricDegrees,double & DistanceBodyToEarthAU,double & DistanceBodyToSunAU,double & DistanceEarthToSunAU)
```

[Разбор связанной реализации](symbols-0598.md#sym-597867)

Комментарий исходника

```
Return the location of a Planetary Body relative to the Earth, expressed in Celestial Coordinates (RA, DEC, Distance)
It requires the Observer location on Earth for more precise computations
This function also returns the distance between bodies, as it can help for Magnitude computations

By default, the relativistic effects are considered (time taken for the light to reach the Observer body location)
This function therefore returns the location of the Planetary Body as if it was seen from the Observer Body Location at this JulianDate
With bIgnoreRelativisticEffect=true, one can ignore this and have the instant location. It can also save some computation cycles for close bodies like Moon. 
With bGeoCentricObserver=true, the observer is expected to be at the Earth center, and the Latitude/longitude are ignored. 

This override can run faster if we provide it with a cache of the Earth Location and Velocity, because it won't recompute it. 
*
```

<a id="sym-598009"></a>

## UCelestialMaths::GetPlanetaryBodyMagnitude

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 124 · prototype

```
double UCelestialMaths::GetPlanetaryBodyMagnitude(EVSOP87BodyType VSOP87BodyType,double DistanceToSunAU,double DistanceToEarthAU,double DistanceEarthToSunAU,double & PhaseAngle)
```

[Разбор связанной реализации](symbols-0598.md#sym-597868)

Комментарий исходника

```
Return the Magnitude of a Planetary Body as seen from the Earth *
```

<a id="sym-598010"></a>

## UCelestialMaths::LocalTimeToUTCTime

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 132 · prototype

```
FDateTime UCelestialMaths::LocalTimeToUTCTime(FDateTime LocalTime,double TimeZoneOffset,bool IsDst)
```

[Разбор связанной реализации](symbols-0598.md#sym-597869)

Комментарий исходника

```
Return the UTC for a specific Local Time, using the TimeZone and Daylight Saving Information *
```

<a id="sym-598011"></a>

## UCelestialMaths::UTCTimeToLocalTime

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 136 · prototype

```
FDateTime UCelestialMaths::UTCTimeToLocalTime(FDateTime UTCTime,double TimeZoneOffset,bool IsDst)
```

[Разбор связанной реализации](symbols-0598.md#sym-597870)

Комментарий исходника

```
Return the Local Time for a specific UTC Time, using the TimeZone and Daylight Saving Information *
```

<a id="sym-598012"></a>

## UCelestialMaths::UTCDateTimeToJulianDate

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 140 · prototype

```
double UCelestialMaths::UTCDateTimeToJulianDate(FDateTime UTCDateTime)
```

[Разбор связанной реализации](symbols-0598.md#sym-597871)

Комментарий исходника

```
Return the Julian Date for a specific UTC Time *
```

<a id="sym-598013"></a>

## UCelestialMaths::JulianDateToUTCDateTime

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 144 · prototype

```
FDateTime UCelestialMaths::JulianDateToUTCDateTime(double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597872)

Комментарий исходника

```
Return the UTC Time for a specific Julian Date *
```

<a id="sym-598014"></a>

## UCelestialMaths::DateTimeToGreenwichMeanSiderealTime

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 152 · prototype

```
double UCelestialMaths::DateTimeToGreenwichMeanSiderealTime(FDateTime UTCDateTime)
```

[Разбор связанной реализации](symbols-0598.md#sym-597873)

Комментарий исходника

```
Return the Greenwich Mean Sidereal Time (GMST) for a specific DateTime, in Degrees

By definition, the provided DateTime has to be the DateTime at the Greenwitch Meridian, so it's a UTC DateTime
```

<a id="sym-598015"></a>

## UCelestialMaths::DateTimeToGreenwichMeanSiderealTimeUnwrapped

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 160 · prototype

```
double UCelestialMaths::DateTimeToGreenwichMeanSiderealTimeUnwrapped(FDateTime UTCDateTime)
```

[Разбор связанной реализации](symbols-0598.md#sym-597874)

Комментарий исходника

```
Return the Greenwich Mean Sidereal Time (GMST) for a specific DateTime, in Degrees, without doing any ModPositive, so unwrapped

By definition, the provided DateTime has to be the DateTime at the Greenwitch Meridian, so it's a UTC DateTime
```

<a id="sym-598016"></a>

## UCelestialMaths::JulianDateToGreenwichMeanSiderealTime

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 165 · prototype

```
double UCelestialMaths::JulianDateToGreenwichMeanSiderealTime(double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597875)

Комментарий исходника

```
Return the Greenwich Mean Sidereal Time (GMST) for a specific Julian Date, In Degrees
```

<a id="sym-598017"></a>

## UCelestialMaths::LocalSideralTime

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 169 · prototype

```
double UCelestialMaths::LocalSideralTime(double LongitudeDegrees,double GreenwichMeanSideralTime)
```

[Разбор связанной реализации](symbols-0598.md#sym-597876)

Комментарий исходника

```
Return the Sidereal Time for a specific Longitude and GMST *
```

<a id="sym-598018"></a>

## UCelestialMaths::JulianDateToGreenwichApparentSiderealTime

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 178 · prototype

```
double UCelestialMaths::JulianDateToGreenwichApparentSiderealTime(double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597877)

Комментарий исходника

```
Return the Greenwich Apparent Sidereal Time (GAST) for a specific UTC DateTime, in Degrees.

The Greenwich apparent sidereal time is obtained by adding a correction to the Greenwich mean sidereal time.
The correction term is called the nutation in right ascension or the equation of the equinoxes.
```

<a id="sym-598019"></a>

## UCelestialMaths::JulianDateToJulianCenturies

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 186 · prototype

```
double UCelestialMaths::JulianDateToJulianCenturies(double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597878)

Комментарий исходника

```
Returns the Julien Centuries

Julian Centuries = (JulianDate - 2451545.0) / 36525.0
```

<a id="sym-598020"></a>

## UCelestialMaths::GetLeapSeconds

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 195 · prototype

```
double UCelestialMaths::GetLeapSeconds(double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597879)

Комментарий исходника

```
Returns the Leap Seconds for a specific Julian Date

A leap second is a one-second adjustment that is occasionally applied to Coordinated Universal Time (UTC), to accommodate the difference between
precise time (International Atomic Time (TAI), as measured by atomic clocks) and imprecise observed solar time (UT1),
which varies due to irregularities and long-term slowdown in the Earth's rotation.
```

<a id="sym-598021"></a>

## UCelestialMaths::InternationalAtomicTimeToTerrestrialTime

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 202 · prototype

```
double UCelestialMaths::InternationalAtomicTimeToTerrestrialTime(double TAI)
```

[Разбор связанной реализации](symbols-0598.md#sym-597880)

Комментарий исходника

```
Returns the Terrestrial Time in SI seconds

 TT = TAI + 32.184 seconds;
```

<a id="sym-598022"></a>

## UCelestialMaths::JulianDateToInternationalAtomicTime

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 209 · prototype

```
double UCelestialMaths::JulianDateToInternationalAtomicTime(double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597881)

Комментарий исходника

```
Returns the International Atomic Time in SI seconds

 TAI = GetLeapSeconds(JulianDate) + DaysToSeconds(JulianDate);
```

<a id="sym-598023"></a>

## UCelestialMaths::SecondsToDay

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 213 · function

```
double UCelestialMaths::SecondsToDay(double Seconds)
```

AST · строки 213–213

```
213 Возвращает Seconds / 86400.0
```

<a id="sym-598024"></a>

## UCelestialMaths::DaysToSeconds

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 217 · function

```
double UCelestialMaths::DaysToSeconds(double Days)
```

AST · строки 217–217

```
217 Возвращает Days * 86400.0
```

<a id="sym-598025"></a>

## UCelestialMaths::JulianDateToVSOP87Time

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 227 · prototype

```
double UCelestialMaths::JulianDateToVSOP87Time(double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597882)

Комментарий исходника

```
Converts a Julian Date to a proper VSOP87Time, suitable for the VSOP87 computations

In the VSOP87 equations, Time is not Julian centuries!
 > Given a Julian date JD expressed in dynamical time T = (TAI+32.184s), the VSOP equations exprect a Time = (T-2451545)/365250
> The denominator is 365250, not 36525.
> That’s because VSOP87 expresses time in units of 10,000 Julian years (1 Julian millennium = 100 centuries = 36,525 × 100 days).
```

<a id="sym-598026"></a>

## UCelestialMaths::ArcsecondsToDegrees

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 237 · function

```
double UCelestialMaths::ArcsecondsToDegrees(double Arcseconds)
```

AST · строки 237–237

```
237 Возвращает Arcseconds / 3600.0
```

<a id="sym-598027"></a>

## UCelestialMaths::ArcsecondsToRadians

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 244 · function

```
double UCelestialMaths::ArcsecondsToRadians(double Arcseconds)
```

AST · строки 244–244

```
244 Возвращает Arcseconds / 3600.0 * UE_PI / 180.0
```

<a id="sym-598028"></a>

## UCelestialMaths::DegreesToArcseconds

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 250 · function

```
double UCelestialMaths::DegreesToArcseconds(double Degrees)
```

AST · строки 250–250

```
250 Возвращает Degrees * 3600.0
```

<a id="sym-598029"></a>

## UCelestialMaths::ModPositive

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 254 · prototype

```
double UCelestialMaths::ModPositive(double Value,double Modulo)
```

[Разбор связанной реализации](symbols-0598.md#sym-597883)

Комментарий исходника

```
Special Mod function that makes sure to always return positive values
```

<a id="sym-598030"></a>

## UCelestialMaths::DegreesToHMS

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 258 · prototype

```
void UCelestialMaths::DegreesToHMS(double DecimalDegrees,int32 & Hours,int32 & Minutes,double & Seconds)
```

[Разбор связанной реализации](symbols-0598.md#sym-597884)

Комментарий исходника

```
Convert Decimal degrees to Hours, Minutes, Seconds ( One Hour equals 15 degrees)
```

<a id="sym-598031"></a>

## UCelestialMaths::DegreesToDMS

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 262 · prototype

```
void UCelestialMaths::DegreesToDMS(double DecimalDegrees,bool & Sign,int32 & Degrees,int32 & Minutes,double & Seconds)
```

[Разбор связанной реализации](symbols-0598.md#sym-597885)

Комментарий исходника

```
Convert decimal degrees to Degrees, Minutes, Seconds, with the appropriate Sign (True if Positive) *
```

<a id="sym-598032"></a>

## UCelestialMaths::GetEarthRotationAngle

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 287 · prototype

```
double UCelestialMaths::GetEarthRotationAngle(double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597886)

Комментарий исходника

```
Retrurn the Earth Rotation Angle (In Degrees) as measured by GMST (Greenwich Mean Sidereal Time)

It refers to the angle of Earth's rotation relative to the fixed stars, specifically the hour angle of the mean vernal equinox as observed from the Greenwich meridian.
It represents how far Earth has rotated since the mean equinox crossed the Greenwich meridian;
It is essentially a way to measure Earth's rotation in angular terms based on a celestial reference point.
```

<a id="sym-598033"></a>

## UCelestialMaths::GeodeticLatLonToECEFXYZAU

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 296 · prototype

```
FVector UCelestialMaths::GeodeticLatLonToECEFXYZAU(double Latitude,double Longitude,double Altitude)
```

[Разбор связанной реализации](symbols-0598.md#sym-597887)

Комментарий исходника

```
Convert Geodetic Lat Lon to Geocentric XYZ position vector in ECEF coordinates, for the WGS84 Ellipsoid.

  Be careful, XYZ coordinates are
   - ECEF Coordinates in the ECEF Right-Handed Frame (not the Left-handed UE ones in UE Units)
   - Expressed in Astronomical Units (AU)
```

<a id="sym-598034"></a>

## UCelestialMaths::ECEFXYZAUToGeodeticLatLon

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 308 · prototype

```
void UCelestialMaths::ECEFXYZAUToGeodeticLatLon(FVector ECEFLocationAU,double & Latitude,double & Longitude,double & AltitudeMeters)
```

[Разбор связанной реализации](symbols-0598.md#sym-597888)

Комментарий исходника

```
Converts a ECEF Location for the WGS84 Ellipsoid into Geodetic Latitude and Longitude.  

  Be careful, XYZ coordinates are
   - ECEF Coordinates in the ECEF Right-Handed Frame (not the Left-handed UE ones in UE Units)
   - Expressed in Astronomical Units (AU)

  Altitude is returned as Meters
```

<a id="sym-598035"></a>

## UCelestialMaths::WGS84GeocentricRadius

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 314 · prototype

```
double UCelestialMaths::WGS84GeocentricRadius(double Latitude)
```

[Разбор связанной реализации](symbols-0598.md#sym-597889)

Комментарий исходника

```
Return the WGS84 Radius (in Meters) for a specific Latitude
```

<a id="sym-598036"></a>

## UCelestialMaths::GetObserverGeocentricLocationAU

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 324 · prototype

```
FVector UCelestialMaths::GetObserverGeocentricLocationAU(double Latitude,double Longitude,double Altitude,double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597890)

Комментарий исходника

```
Return the Geocentric position of an observer located at the Earth surface, considering the rotation at this specific JulianDate, using the Greenwich Apparent Didereal Time.

 The position is expressed relatively to the earth center, but on the solar system reference frame.
 Coordinates are Expressed in Astronomical Units (AU)
```

<a id="sym-598037"></a>

## UCelestialMaths::EquationOfTheEquinoxes

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 331 · prototype

```
double UCelestialMaths::EquationOfTheEquinoxes(double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597891)

Комментарий исходника

```
Return the nutation in right ascension ( aka the equation of the equinoxes) in Degrees

This correction term is used when computing the Greenwich apparent sidereal from the Greenwich mean sidereal time
```

<a id="sym-598038"></a>

## UCelestialMaths::Nutation2000BTruncated

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 335 · prototype

```
void UCelestialMaths::Nutation2000BTruncated(double JulianDate,double & DeltaPsiDegrees,double & DeltaEpsilonDegrees)
```

[Разбор связанной реализации](symbols-0598.md#sym-597892)

Комментарий исходника

```
Approximation of the IAU2000A/B nutation model used in the Equation Of The Equinoxes, accurate enough for VSOP87 computations
```

<a id="sym-598039"></a>

## UCelestialMaths::GetEarthCenterTransformECEF

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 341 · prototype

```
FTransform UCelestialMaths::GetEarthCenterTransformECEF(double Latitude,double Longitude,double Altitude)
```

[Разбор связанной реализации](symbols-0598.md#sym-597893)

Комментарий исходника

```
Return the Transformation to apply to a WGS84 Ellipsoid model so that its location in Lat,long,Altitude is tangent to the Origin
 The Transform is expressed in the ECEF Frame (Location units are meters, right-handed ECEF Frame)
```

<a id="sym-598040"></a>

## UCelestialMaths::GetEarthCenterTransformUEFrame

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 350 · prototype

```
FTransform UCelestialMaths::GetEarthCenterTransformUEFrame(double Latitude,double Longitude,double Altitude,bool Geocentric)
```

[Разбор связанной реализации](symbols-0598.md#sym-597894)

Комментарий исходника

```
Return the Transformation to apply to a WGS84 Ellipsoid model so that its location in Lat,long,Altitude is tangent to the Origin
It's used to locate the Rotating Celestial Vault for a specific UE Origin
The Transform is expressed in the UE Frame (Location units are UE Units, left-handed Unreal Frame)

With Geocentric=true, the observer is expected to be at the Earth center, Latitude/longitude are ignored and this function returns an ECEF-Oriented transform.
```

<a id="sym-598041"></a>

## UCelestialMaths::GetPrecessionMatrix

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 357 · prototype

```
FMatrix UCelestialMaths::GetPrecessionMatrix(double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597895)

Комментарий исходника

```
Return the Precession Matrix 
   The Precession matrix transforms coordinates from one equatorial reference epoch to another by accounting for Earth’s long-term, secular drift of its rotation axis (precession of the equinox).
   It's used to compute RA, DEC between the J2000 Epoch and a specific date. (Earth’s rotation axis slowly traces a ~26,000-year cone because of gravitational torques from the Moon and Sun.)
```

<a id="sym-598042"></a>

## UCelestialMaths::GetNutationMatrix

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 363 · prototype

```
FMatrix UCelestialMaths::GetNutationMatrix(double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597896)

Комментарий исходника

```
Return the Nutation Matrix 
  The Nutation matrix accounts for Nutation, the small, periodic wobble of Earth’s rotation axis – when transforming between “mean” and “true” celestial coordinate frames.
```

<a id="sym-598043"></a>

## UCelestialMaths::ComputeAberration

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 370 · prototype

```
FVector UCelestialMaths::ComputeAberration(const FVector & TopocentricTargetLocationAU,const FVector & EarthVelocity)
```

[Разбор связанной реализации](symbols-0598.md#sym-597897)

Комментарий исходника

```
Compute the Aberration of an object located far from the Earth.
  In astronomy, Aberration is an apparent shift in the observed position of a celestial object caused by the finite speed of light combined with the motion of the observer.
  It is not an optical distortion — it’s a relativistic effect due to the fact that light takes time to reach you while you are moving.
```

<a id="sym-598044"></a>

## UCelestialMaths::GetSunInformation

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 379 · prototype

```
FStellarBody UCelestialMaths::GetSunInformation(double JulianDate,double ObserverLatitude,double ObserverLongitude,bool bGeoCentric)
```

[Разбор связанной реализации](symbols-0598.md#sym-597898)

Комментарий исходника

```
Compute all Sun Properties for a specific JulianDate
```

<a id="sym-598045"></a>

## UCelestialMaths::GetSunInformation_UsingKnownState

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 387 · prototype

```
FStellarBody UCelestialMaths::GetSunInformation_UsingKnownState(double JulianDate,const FPlanetaryBodyKinematicState & EarthKinematicState,double ObserverLatitude,double ObserverLongitude,bool bGeoCentric)
```

[Разбор связанной реализации](symbols-0598.md#sym-597899)

Комментарий исходника

```
Compute all Sun Properties for a specific JulianDate

This override can run faster if we provide it with a cache of the Earth Location and Velocity, because it won't recompute it.
if bGeocentric is true, Latitude and Longitude are ignored.
```

<a id="sym-598046"></a>

## UCelestialMaths::GetMoonNormalizedAgeSimple

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 396 · prototype

```
double UCelestialMaths::GetMoonNormalizedAgeSimple(double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597900)

Комментарий исходника

```
Returns the Moon Phase for a specific Date

 This is an approximate computation using a number of lunar cycles with a synodic month equals to 29.53059 days
 Not very precise over more than 1 centuries before of after 2025
```

<a id="sym-598047"></a>

## UCelestialMaths::GetSpeedOfLight

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 404 · function

```
double UCelestialMaths::GetSpeedOfLight()
```

AST · строки 404–404

```
404 Возвращает UCelestialMaths::SpeedOfLightMetersPerSeconds
```

<a id="sym-598048"></a>

## UCelestialMaths::AstronomicalUnitsToMeters

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 411 · function

```
double UCelestialMaths::AstronomicalUnitsToMeters(double AU)
```

AST · строки 411–411

```
411 Возвращает AU * AstronomicalUnitsMeters
```

<a id="sym-598049"></a>

## UCelestialMaths::MetersToAstronomicalUnits

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 418 · function

```
double UCelestialMaths::MetersToAstronomicalUnits(double Meters)
```

AST · строки 418–418

```
418 Возвращает Meters / AstronomicalUnitsMeters
```

<a id="sym-598050"></a>

## UCelestialMaths::ParsecsToAstronomicalUnits

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 425 · function

```
double UCelestialMaths::ParsecsToAstronomicalUnits(double Parsecs)
```

AST · строки 425–425

```
425 Возвращает Parsecs * ParsecAstronomicalUnits
```

<a id="sym-598051"></a>

## UCelestialMaths::AstronomicalUnitsToParsec

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 432 · function

```
double UCelestialMaths::AstronomicalUnitsToParsec(double AU)
```

AST · строки 432–432

```
432 Возвращает AU / ParsecAstronomicalUnits
```

<a id="sym-598052"></a>

## UCelestialMaths::XYZToRADEC_RH

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 436 · prototype

```
void UCelestialMaths::XYZToRADEC_RH(FVector XYZ,double & RADegrees,double & DECDegrees,double & Radius)
```

[Разбор связанной реализации](symbols-0598.md#sym-597901)

Комментарий исходника

```
Convert Cartesian Coordinates to Polar Coordinates, using a Righ-Handed Frame
```

<a id="sym-598053"></a>

## UCelestialMaths::RADECToXYZ_RH

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 440 · prototype

```
FVector UCelestialMaths::RADECToXYZ_RH(double RADegrees,double DECDegrees,double Radius)
```

[Разбор связанной реализации](symbols-0598.md#sym-597902)

Комментарий исходника

```
Convert Polar Coordinates to Cartesian Coordinates, using a Righ-Handed Frame
```

<a id="sym-598054"></a>

## UCelestialMaths::GetPreciseVectorString

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 444 · prototype

```
FString UCelestialMaths::GetPreciseVectorString(FVector Vector,int32 MinimumFractionalDigits=10)
```

[Разбор связанной реализации](symbols-0598.md#sym-597903)

Комментарий исходника

```
Returns a String displaying a vector with a large number of digits
```

<a id="sym-598055"></a>

## UCelestialMaths::Conv_CelestialBodyToString

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 448 · prototype

```
FString UCelestialMaths::Conv_CelestialBodyToString(const FCelestialBody & CelestialBody)
```

[Разбор связанной реализации](symbols-0598.md#sym-597904)

Комментарий исходника

```
Celestial Body String Builder
```

<a id="sym-598056"></a>

## UCelestialMaths::Conv_PlanetaryBodyToString

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 452 · prototype

```
FString UCelestialMaths::Conv_PlanetaryBodyToString(const FPlanetaryBody & PlanetaryBody)
```

[Разбор связанной реализации](symbols-0598.md#sym-597905)

Комментарий исходника

```
Planetary Body String Builder
```

<a id="sym-598057"></a>

## UCelestialMaths::Conv_StellarBodyToString

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 456 · prototype

```
FString UCelestialMaths::Conv_StellarBodyToString(const FStellarBody & StellarBody)
```

[Разбор связанной реализации](symbols-0598.md#sym-597906)

Комментарий исходника

```
Stellar Body ToString String Builder
```

<a id="sym-598058"></a>

## UCelestialMaths::Conv_RightAscensionToString

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 460 · prototype

```
FString UCelestialMaths::Conv_RightAscensionToString(const double & RightAscensionHours)
```

[Разбор связанной реализации](symbols-0598.md#sym-597907)

Комментарий исходника

```
Right Ascension String Builder
```

<a id="sym-598059"></a>

## UCelestialMaths::Conv_DeclinationToString

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 464 · prototype

```
FString UCelestialMaths::Conv_DeclinationToString(const double & DecDegrees)
```

[Разбор связанной реализации](symbols-0598.md#sym-597908)

Комментарий исходника

```
Declination String Builder
```

<a id="sym-598060"></a>

## UCelestialMaths::Conv_HMSToString

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 468 · prototype

```
FString UCelestialMaths::Conv_HMSToString(int32 Hours,int32 Minutes,double Seconds)
```

[Разбор связанной реализации](symbols-0598.md#sym-597909)

Комментарий исходника

```
HMS String Builder
```

<a id="sym-598061"></a>

## UCelestialMaths::Conv_DMSToString

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 472 · prototype

```
FString UCelestialMaths::Conv_DMSToString(bool Sign,int32 Degrees,int32 Minutes,double Seconds)
```

[Разбор связанной реализации](symbols-0598.md#sym-597910)

Комментарий исходника

```
DMS String Builder
```

<a id="sym-598062"></a>

## UCelestialMaths::Conv_DegreesToHMSString

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 476 · prototype

```
FString UCelestialMaths::Conv_DegreesToHMSString(double Degrees)
```

[Разбор связанной реализации](symbols-0598.md#sym-597911)

Комментарий исходника

```
HMS String Builder
```

<a id="sym-598063"></a>

## UCelestialMaths::Conv_DegreesToDMSString

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 480 · prototype

```
FString UCelestialMaths::Conv_DegreesToDMSString(double Degrees)
```

[Разбор связанной реализации](symbols-0598.md#sym-597912)

Комментарий исходника

```
DMS String Builder
```

<a id="sym-598064"></a>

## UCelestialMaths::FloorForJulianDate

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 492 · prototype

```
int32 UCelestialMaths::FloorForJulianDate(double JulianDate)
```

[Разбор связанной реализации](symbols-0598.md#sym-597913)

Комментарий исходника

```
Because the Dates are expressed around Jan 1, 4713 BC, we need a special Floor function to have the right years continuity

Special "Math.floor()" function used by dateToJulianDate()
```

<a id="sym-598065"></a>

## UCelestialMaths::GetRotationXMatrix

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 495 · prototype

```
FMatrix UCelestialMaths::GetRotationXMatrix(double AngleRadians)
```

[Разбор связанной реализации](symbols-0598.md#sym-597914)

Комментарий исходника

```
Return a Rotation Matrix around X, for Precession/Nutation computations
```

<a id="sym-598066"></a>

## UCelestialMaths::GetRotationYMatrix

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 498 · prototype

```
FMatrix UCelestialMaths::GetRotationYMatrix(double AngleRadians)
```

[Разбор связанной реализации](symbols-0598.md#sym-597915)

Комментарий исходника

```
Return a Rotation Matrix around Y, for Precession/Nutation computations
```

<a id="sym-598067"></a>

## UCelestialMaths::GetRotationZMatrix

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialMaths.h, строка 501 · prototype

```
FMatrix UCelestialMaths::GetRotationZMatrix(double AngleRadians)
```

[Разбор связанной реализации](symbols-0598.md#sym-597916)

Комментарий исходника

```
Return a Rotation Matrix around Z, for Precession/Nutation computations
```

<a id="sym-598068"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVault.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCelestialVault,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-598069"></a>

## FCelestialVaultModule::StartupModule

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVault.h, строка 14 · prototype

```
void FCelestialVaultModule::StartupModule()
```

[Разбор связанной реализации](symbols-0598.md#sym-597918)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-598070"></a>

## FCelestialVaultModule::ShutdownModule

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVault.h, строка 15 · prototype

```
void FCelestialVaultModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0598.md#sym-597919)

<a id="sym-598071"></a>

## ACelestialVaultDaySequenceActor::ACelestialVaultDaySequenceActor

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 42 · prototype

```
ACelestialVaultDaySequenceActor::ACelestialVaultDaySequenceActor(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0598.md#sym-597920)

<a id="sym-598072"></a>

## ACelestialVaultDaySequenceActor::IsDaylightSavingsNow

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 150 · prototype

```
bool ACelestialVaultDaySequenceActor::IsDaylightSavingsNow() const
```

[Разбор связанной реализации](symbols-0598.md#sym-597921)

Комментарий исходника

```
Return true if the current Date and Time of the Celestial Vault Actor is inside the Daylight savings period
```

<a id="sym-598073"></a>

## ACelestialVaultDaySequenceActor::IsDaylightSavingsAtTimeOfDay

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 154 · prototype

```
bool ACelestialVaultDaySequenceActor::IsDaylightSavingsAtTimeOfDay(double TimeOfDay) const
```

[Разбор связанной реализации](symbols-0598.md#sym-597922)

Комментарий исходника

```
Return true if the current Date Celestial Vault Actor with an arbitrary Time of day is inside the Daylight savings period
```

<a id="sym-598074"></a>

## ACelestialVaultDaySequenceActor::BeginPlay

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 341 · prototype

```
void ACelestialVaultDaySequenceActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0598.md#sym-597923)

Комментарий исходника

```
BeginPlay and OnConstruction overrides auto-register this actor with the DaySequenceSubsystem.
```

<a id="sym-598075"></a>

## ACelestialVaultDaySequenceActor::OnConstruction

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 342 · prototype

```
void ACelestialVaultDaySequenceActor::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0598.md#sym-597924)

<a id="sym-598076"></a>

## ACelestialVaultDaySequenceActor::Tick

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 343 · prototype

```
void ACelestialVaultDaySequenceActor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0598.md#sym-597925)

<a id="sym-598077"></a>

## ACelestialVaultDaySequenceActor::SequencePlayerUpdated

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 346 · prototype

```
void ACelestialVaultDaySequenceActor::SequencePlayerUpdated(float CurrentTime,float PreviousTime)
```

[Разбор связанной реализации](symbols-0598.md#sym-597926)

Комментарий исходника

```
Called when the sequence is updated
```

<a id="sym-598078"></a>

## ACelestialVaultDaySequenceActor::PostRegisterAllComponents

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 349 · prototype

```
void ACelestialVaultDaySequenceActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0598.md#sym-597927)

<a id="sym-598079"></a>

## ACelestialVaultDaySequenceActor::UnregisterAllComponents

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 350 · prototype

```
void ACelestialVaultDaySequenceActor::UnregisterAllComponents(bool bForReregister=false)
```

[Разбор связанной реализации](symbols-0598.md#sym-597928)

<a id="sym-598080"></a>

## ACelestialVaultDaySequenceActor::Stop

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 356 · prototype

```
void ACelestialVaultDaySequenceActor::Stop()
```

[Разбор связанной реализации](symbols-0598.md#sym-597929)

Комментарий исходника

```
Reset the sequence to its initial state: Initial Day + Initial Time of Day
```

<a id="sym-598081"></a>

## ACelestialVaultDaySequenceActor::GetDate

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 360 · prototype

```
FDateTime ACelestialVaultDaySequenceActor::GetDate() const
```

[Разбор связанной реализации](symbols-0598.md#sym-597931)

Комментарий исходника

```
Returns the current defined day, without any Time, because the Time will be controlled by the DaySequence Time of day - Uses "Now" or the Year/Month/Day properties
```

<a id="sym-598082"></a>

## ACelestialVaultDaySequenceActor::GetDateAndTime

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 364 · prototype

```
FDateTime ACelestialVaultDaySequenceActor::GetDateAndTime() const
```

[Разбор связанной реализации](symbols-0598.md#sym-597932)

Комментарий исходника

```
Returns the current defined day, with the Time defined by the DaySequence Time of day
```

<a id="sym-598083"></a>

## ACelestialVaultDaySequenceActor::GetJulianDate

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 368 · prototype

```
double ACelestialVaultDaySequenceActor::GetJulianDate() const
```

[Разбор связанной реализации](symbols-0598.md#sym-597933)

Комментарий исходника

```
Returns the current defined day, with the Time defined by the DaySequence Time of day
```

<a id="sym-598084"></a>

## ACelestialVaultDaySequenceActor::ComputeSunInfo

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 372 · prototype

```
FStellarBody ACelestialVaultDaySequenceActor::ComputeSunInfo(double JulianDate) const
```

[Разбор связанной реализации](symbols-0598.md#sym-597934)

Комментарий исходника

```
Returns the Celestial Info for the Sun, at a specific Julian Date
```

<a id="sym-598085"></a>

## ACelestialVaultDaySequenceActor::ComputeCurrentSunInfo

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 376 · prototype

```
FStellarBody ACelestialVaultDaySequenceActor::ComputeCurrentSunInfo() const
```

[Разбор связанной реализации](symbols-0598.md#sym-597935)

Комментарий исходника

```
Returns the Celestial Info for the Sun, at current the Date and Time
```

<a id="sym-598086"></a>

## ACelestialVaultDaySequenceActor::ComputeSunInfo_UsingKnownState

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 380 · prototype

```
FStellarBody ACelestialVaultDaySequenceActor::ComputeSunInfo_UsingKnownState(double JulianDate,const FPlanetaryBodyKinematicState & EarthKinematicState) const
```

[Разбор связанной реализации](symbols-0598.md#sym-597936)

Комментарий исходника

```
Returns the Celestial Info for the Sun, at a specific Julian Date
```

<a id="sym-598087"></a>

## ACelestialVaultDaySequenceActor::ComputeMoonInfo

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 384 · prototype

```
FPlanetaryBody ACelestialVaultDaySequenceActor::ComputeMoonInfo(double JulianDate) const
```

[Разбор связанной реализации](symbols-0598.md#sym-597937)

Комментарий исходника

```
Returns the Celestial Info for the Moon, at a specific Julian Date
```

<a id="sym-598088"></a>

## ACelestialVaultDaySequenceActor::ComputeCurrentMoonInfo

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 388 · prototype

```
FPlanetaryBody ACelestialVaultDaySequenceActor::ComputeCurrentMoonInfo() const
```

[Разбор связанной реализации](symbols-0598.md#sym-597938)

Комментарий исходника

```
Returns the Celestial Info for the Moon, at current the Date and Time
```

<a id="sym-598089"></a>

## ACelestialVaultDaySequenceActor::ComputeMoonInfo_UsingKnownState

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 392 · prototype

```
FPlanetaryBody ACelestialVaultDaySequenceActor::ComputeMoonInfo_UsingKnownState(double JulianDate,const FPlanetaryBodyKinematicState & EarthKinematicState) const
```

[Разбор связанной реализации](symbols-0598.md#sym-597939)

Комментарий исходника

```
Returns the Celestial Info for the Moon, at a specific Julian Date
```

<a id="sym-598090"></a>

## ACelestialVaultDaySequenceActor::SetMoonDiscAge

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 396 · prototype

```
void ACelestialVaultDaySequenceActor::SetMoonDiscAge(float InMoonAge)
```

[Разбор связанной реализации](symbols-0598.md#sym-597940)

Комментарий исходника

```
Manually set the Moon Age (Phase)
```

<a id="sym-598091"></a>

## ACelestialVaultDaySequenceActor::GetClosestStar

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 402 · prototype

```
bool ACelestialVaultDaySequenceActor::GetClosestStar(FVector ObserverLocation,FVector LookupDirection,double ThresholdAngleDegree,FStellarBody & FoundStarInfo,FTransform & StarTransform)
```

[Разбор связанной реализации](symbols-0598.md#sym-597941)

Комментарий исходника

```
Return the Celestial Information of the Star closest to a specific direction, within an angle threshold
```

<a id="sym-598092"></a>

## ACelestialVaultDaySequenceActor::GetClosestPlanetaryBody

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 406 · prototype

```
bool ACelestialVaultDaySequenceActor::GetClosestPlanetaryBody(FVector StartPosition,FVector LookupDirection,double ThresholdAngleDegree,FPlanetaryBody & FoundPlanetaryBodyInfo,FTransform & BodyTransform)
```

[Разбор связанной реализации](symbols-0598.md#sym-597942)

Комментарий исходника

```
Return the Celestial Information of the Planetary Body (moon, planet) closest to a specific direction, within an angle threshold
```

<a id="sym-598093"></a>

## ACelestialVaultDaySequenceActor::GetPlanetaryBodyByVSOP87Type

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 410 · prototype

```
bool ACelestialVaultDaySequenceActor::GetPlanetaryBodyByVSOP87Type(EVSOP87BodyType VSOP87Type,FPlanetaryBody & FoundPlanetaryBodyInfo,FTransform & BodyTransform)
```

[Разбор связанной реализации](symbols-0598.md#sym-597943)

Комментарий исходника

```
Return the Celestial Information of a specific Planetary Body (by its orbit type)
```

<a id="sym-598094"></a>

## ACelestialVaultDaySequenceActor::GetCelestialVaultAngle

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 414 · prototype

```
double ACelestialVaultDaySequenceActor::GetCelestialVaultAngle(double TimeOfDay) const
```

[Разбор связанной реализации](symbols-0598.md#sym-597944)

Комментарий исходника

```
Returns the Vault Angle for a specific time - This is the GMST angle...
```

<a id="sym-598095"></a>

## ACelestialVaultDaySequenceActor::PostEditChangeProperty

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 418 · prototype

```
void ACelestialVaultDaySequenceActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0598.md#sym-597945)

<a id="sym-598096"></a>

## ACelestialVaultDaySequenceActor::PostEditChangeChainProperty

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 419 · prototype

```
void ACelestialVaultDaySequenceActor::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0598.md#sym-597946)

<a id="sym-598097"></a>

## ACelestialVaultDaySequenceActor::InitStarsComponent

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 424 · prototype

```
void ACelestialVaultDaySequenceActor::InitStarsComponent()
```

[Разбор связанной реализации](symbols-0598.md#sym-597947)

<a id="sym-598098"></a>

## ACelestialVaultDaySequenceActor::InitPlanetsComponent

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 425 · prototype

```
void ACelestialVaultDaySequenceActor::InitPlanetsComponent()
```

[Разбор связанной реализации](symbols-0598.md#sym-597950)

<a id="sym-598099"></a>

## ACelestialVaultDaySequenceActor::GetPlanetaryBodyInfo_UsingKnownState

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 426 · prototype

```
FPlanetaryBody ACelestialVaultDaySequenceActor::GetPlanetaryBodyInfo_UsingKnownState(double JulianDay,const FPlanetaryBodyInputData & InputPlanetaryBody,const FPlanetaryBodyKinematicState & EarthKinematicState,bool bIgnoreRelativisticEffect=false) const
```

[Разбор связанной реализации](symbols-0598.md#sym-597952)

<a id="sym-598100"></a>

## ACelestialVaultDaySequenceActor::UpdatePlanetCenter

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 427 · prototype

```
void ACelestialVaultDaySequenceActor::UpdatePlanetCenter()
```

[Разбор связанной реализации](symbols-0598.md#sym-597953)

<a id="sym-598101"></a>

## ACelestialVaultDaySequenceActor::RebuildAll

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 430 · prototype

```
void ACelestialVaultDaySequenceActor::RebuildAll()
```

[Разбор связанной реализации](symbols-0598.md#sym-597954)

<a id="sym-598102"></a>

## ACelestialVaultDaySequenceActor::UpdateBodiesMotion

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 441 · prototype

```
void ACelestialVaultDaySequenceActor::UpdateBodiesMotion()
```

[Разбор связанной реализации](symbols-0598.md#sym-597955)

Комментарий исходника

```
Moves the celestial bodies when the DaySequence is updated
 The motion cache is automatically build when a state is queried, ensuring we have the proper keyframe around the current time of day 
*
```

<a id="sym-598103"></a>

## ACelestialVaultDaySequenceActor::ResetBodyMotionCache

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 444 · prototype

```
void ACelestialVaultDaySequenceActor::ResetBodyMotionCache()
```

[Разбор связанной реализации](symbols-0598.md#sym-597956)

Комментарий исходника

```
Clear the Bodies Motion Cache for the relevant objects - Sun, Moon, Vault *
```

<a id="sym-598104"></a>

## ACelestialVaultDaySequenceActor::EnsureKeysAroundTimeOfDay

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 447 · prototype

```
void ACelestialVaultDaySequenceActor::EnsureKeysAroundTimeOfDay(double TimeOfDay)
```

[Разбор связанной реализации](symbols-0598.md#sym-597957)

Комментарий исходника

```
Check if we have the proper keyframes around the desired Time of Day. If not, it will add them
```

<a id="sym-598105"></a>

## ACelestialVaultDaySequenceActor::AddBodyMotionCacheKey

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 450 · prototype

```
void ACelestialVaultDaySequenceActor::AddBodyMotionCacheKey(double CurveKeyTimeHour)
```

[Разбор связанной реализации](symbols-0598.md#sym-597958)

Комментарий исходника

```
Compute and Add a new KeyFrame in the cache
```

<a id="sym-598106"></a>

## ACelestialVaultDaySequenceActor::DebugDrawCallback

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/CelestialVaultDaySequenceActor.h, строка 467 · prototype

```
void ACelestialVaultDaySequenceActor::DebugDrawCallback(UCanvas * Canvas,APlayerController * PC) const
```

[Разбор связанной реализации](symbols-0598.md#sym-597930)

<a id="sym-598107"></a>

## FDaylightSavingsRule::ClampToValidDate

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/DaylightSavings.h, строка 92 · function

```
void FDaylightSavingsRule::ClampToValidDate(int32 Year)
```

AST · строки 92–96

```
94 Объявляет — const int32 MaxDays = FDateTime::DaysInMonth(Year, FMath::Clamp(static_cast<int32>(Month), 1 , 12));
95 Записывает в DayOfMonth значение FMath::Clamp(DayOfMonth, 1, MaxDays)
```

<a id="sym-598108"></a>

## UDaylightSavings::ToDate

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/DaylightSavings.h, строка 109 · prototype

```
FDateTime UDaylightSavings::ToDate(const FDaylightSavingsRule & DaylightSavingsRule,int Year)
```

[Разбор связанной реализации](symbols-0598.md#sym-597959)

Комментарий исходника

```
Return the Date defined by a specific Daylight Saving Rule
```

<a id="sym-598109"></a>

## UDaylightSavings::ToString

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/DaylightSavings.h, строка 113 · prototype

```
FString UDaylightSavings::ToString(const FDaylightSavingsRule & DaylightSavingsRule)
```

[Разбор связанной реализации](symbols-0598.md#sym-597960)

Комментарий исходника

```
Return the Date String defined by a specific Daylight Saving Rule
```

<a id="sym-598110"></a>

## UDaylightSavings::GetWeekDay

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/DaylightSavings.h, строка 117 · prototype

```
EWeekDay UDaylightSavings::GetWeekDay(FDateTime Date)
```

[Разбор связанной реализации](symbols-0598.md#sym-597961)

Комментарий исходника

```
Return the Day for a specific Date
```

<a id="sym-598111"></a>

## UDaylightSavings::NthWeekdayInMonth

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/DaylightSavings.h, строка 121 · prototype

```
int UDaylightSavings::NthWeekdayInMonth(int Year,EMonth Month,EWeekDay Weekday,int Nth)
```

[Разбор связанной реализации](symbols-0598.md#sym-597962)

Комментарий исходника

```
Return the nth Weekday in a Month for a specific Year and Month - Returns (1..31), or 0 if the nth weekday does not exist
```

<a id="sym-598112"></a>

## UDaylightSavings::LastWeekdayInMonth

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/DaylightSavings.h, строка 125 · prototype

```
int UDaylightSavings::LastWeekdayInMonth(int Year,EMonth Month,EWeekDay Weekday)
```

[Разбор связанной реализации](symbols-0598.md#sym-597963)

Комментарий исходника

```
Return the Date of the Last Weekday in a Month for a specific Year and Month (1..31)
```

<a id="sym-598113"></a>

## UDaylightSavings::IsDaylightSavings

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/DaylightSavings.h, строка 129 · prototype

```
bool UDaylightSavings::IsDaylightSavings(FDateTime DateTime,EDaylightSavingsMode Mode,double Latitude,FDaylightSavingsRule StartDay,FDaylightSavingsRule EndDay,int SwitchHour)
```

[Разбор связанной реализации](symbols-0598.md#sym-597967)

Комментарий исходника

```
Check if a specific date is inside a Daylight saving range defined by its rules.
```

<a id="sym-598114"></a>

## UDaylightSavings::GetMonthString

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/DaylightSavings.h, строка 132 · prototype

```
FString UDaylightSavings::GetMonthString(EMonth Month)
```

[Разбор связанной реализации](symbols-0598.md#sym-597964)

<a id="sym-598115"></a>

## UDaylightSavings::GetDayString

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/DaylightSavings.h, строка 133 · prototype

```
FString UDaylightSavings::GetDayString(EWeekDay Day)
```

[Разбор связанной реализации](symbols-0598.md#sym-597965)

<a id="sym-598116"></a>

## UDaylightSavings::GetOrdinalSuffix

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/DaylightSavings.h, строка 134 · prototype

```
FString UDaylightSavings::GetOrdinalSuffix(int32 Number)
```

[Разбор связанной реализации](symbols-0598.md#sym-597966)

<a id="sym-598117"></a>

## UVSOP87::GetMercuryLocation

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 30 · prototype

```
FVector UVSOP87::GetMercuryLocation(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597968)

Комментарий исходника

```
Return the Mercury location in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598118"></a>

## UVSOP87::GetMercuryVelocity

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 34 · prototype

```
FVector UVSOP87::GetMercuryVelocity(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597969)

Комментарий исходника

```
Return the Mercury velocity in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598119"></a>

## UVSOP87::GetVenusLocation

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 38 · prototype

```
FVector UVSOP87::GetVenusLocation(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597970)

Комментарий исходника

```
Return the Venus location in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598120"></a>

## UVSOP87::GetVenusVelocity

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 42 · prototype

```
FVector UVSOP87::GetVenusVelocity(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597971)

Комментарий исходника

```
Return the Venus velocity in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598121"></a>

## UVSOP87::GetEarthLocation

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 46 · prototype

```
FVector UVSOP87::GetEarthLocation(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597972)

Комментарий исходника

```
Return the Earth location in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598122"></a>

## UVSOP87::GetEarthVelocity

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 50 · prototype

```
FVector UVSOP87::GetEarthVelocity(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597973)

Комментарий исходника

```
Return the Earth velocity in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598123"></a>

## UVSOP87::GetEMBLocation

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 54 · prototype

```
FVector UVSOP87::GetEMBLocation(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597974)

Комментарий исходника

```
Return the Earth Moon Barycenter location in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598124"></a>

## UVSOP87::GetEMBVelocity

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 58 · prototype

```
FVector UVSOP87::GetEMBVelocity(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597975)

Комментарий исходника

```
Return the Earth Moon Barycenter velocity in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598125"></a>

## UVSOP87::GetMoonLocation

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 62 · prototype

```
FVector UVSOP87::GetMoonLocation(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597976)

Комментарий исходника

```
Return the Moon location in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598126"></a>

## UVSOP87::GetMoonVelocity

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 66 · prototype

```
FVector UVSOP87::GetMoonVelocity(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597977)

Комментарий исходника

```
Return the Moon velocity in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598127"></a>

## UVSOP87::GetMarsLocation

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 70 · prototype

```
FVector UVSOP87::GetMarsLocation(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597978)

Комментарий исходника

```
Return the Mars location in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598128"></a>

## UVSOP87::GetMarsVelocity

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 74 · prototype

```
FVector UVSOP87::GetMarsVelocity(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597979)

Комментарий исходника

```
Return the Mars velocity in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598129"></a>

## UVSOP87::GetJupiterLocation

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 78 · prototype

```
FVector UVSOP87::GetJupiterLocation(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597980)

Комментарий исходника

```
Return the Jupiter location in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598130"></a>

## UVSOP87::GetJupiterVelocity

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 82 · prototype

```
FVector UVSOP87::GetJupiterVelocity(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597981)

Комментарий исходника

```
Return the Jupiter velocity in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598131"></a>

## UVSOP87::GetSaturnLocation

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 86 · prototype

```
FVector UVSOP87::GetSaturnLocation(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597982)

Комментарий исходника

```
Return the Saturn location in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598132"></a>

## UVSOP87::GetSaturnVelocity

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 90 · prototype

```
FVector UVSOP87::GetSaturnVelocity(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597983)

Комментарий исходника

```
Return the Saturn velocity in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598133"></a>

## UVSOP87::GetUranusLocation

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 94 · prototype

```
FVector UVSOP87::GetUranusLocation(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597984)

Комментарий исходника

```
Return the Uranus location in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598134"></a>

## UVSOP87::GetUranusVelocity

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 98 · prototype

```
FVector UVSOP87::GetUranusVelocity(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597985)

Комментарий исходника

```
Return the Uranus velocity in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598135"></a>

## UVSOP87::GetNeptuneLocation

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 102 · prototype

```
FVector UVSOP87::GetNeptuneLocation(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597986)

Комментарий исходника

```
Return the Neptune location in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598136"></a>

## UVSOP87::GetNeptuneVelocity

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 106 · prototype

```
FVector UVSOP87::GetNeptuneVelocity(double VSOP87Time,EVSOP87Accuracy Accuracy)
```

[Разбор связанной реализации](symbols-0598.md#sym-597987)

Комментарий исходника

```
Return the Neptune velocity in the VSOP87 Dynamical Ecliptic Frame J2000 - Note the input time is a specific VSOP87 Time, not Julian Days
```

<a id="sym-598137"></a>

## UVSOP87::EvaluateCoordinate

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 111 · prototype

```
double UVSOP87::EvaluateCoordinate(const VSOP87Block (& Blocks)[6],const int32 IndexesForAccuracy[6],double VSOP87Time)
```

[Разбор связанной реализации](symbols-0598.md#sym-597988)

Комментарий исходника

```
Evaluate the VSOP87 Coefficients for the data arrays a of specific body, to compute its Location
```

<a id="sym-598138"></a>

## UVSOP87::EvaluateVelocity

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/VSOP87.h, строка 114 · prototype

```
double UVSOP87::EvaluateVelocity(const VSOP87Block (& Blocks)[6],const int32 IndexesForAccuracy[6],double VSOP87Time)
```

[Разбор связанной реализации](symbols-0598.md#sym-597989)

Комментарий исходника

```
Evaluate the VSOP87 Coefficients for the data arrays a of specific body, to compute its Velocity
```

<a id="sym-598139"></a>

## IViewportCameraProvider::~IViewportCameraProvider

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/ViewportCameraProvider.h, строка 13 · prototype

```
IViewportCameraProvider::~IViewportCameraProvider()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-598140"></a>

## IViewportCameraProvider::GetCamera

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/ViewportCameraProvider.h, строка 15 · prototype

```
bool IViewportCameraProvider::GetCamera(FVector & OutLocation,FRotator & OutRotation) const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-598141"></a>

## FRuntimeCameraProvider::GetCamera

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/ViewportCameraProvider.h, строка 24 · prototype

```
bool FRuntimeCameraProvider::GetCamera(FVector & OutLocation,FRotator & OutRotation) const
```

[Разбор связанной реализации](symbols-0598.md#sym-597990)

<a id="sym-598142"></a>

## GetCameraProvider

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/ViewportCameraProvider.h, строка 29 · prototype

```
IViewportCameraProvider * GetCameraProvider()
```

[Разбор связанной реализации](symbols-0598.md#sym-597991)

Комментарий исходника

```
Global accessor
```

<a id="sym-598143"></a>

## SetCameraProvider

Plugins/Runtime/CelestialVault/Source/CelestialVault/Public/ViewportCameraProvider.h, строка 30 · prototype

```
void SetCameraProvider(IViewportCameraProvider * InProvider)
```

[Разбор связанной реализации](symbols-0598.md#sym-597992)

<a id="sym-598144"></a>

## FCelestialVaultEditorModule::StartupModule

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/CelestialVaultEditor.cpp, строка 17 · function

```
void FCelestialVaultEditorModule::StartupModule()
```

AST · строки 17–24

```
19 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
21 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FDaylightSavingsRule::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDaylightSavingsCustomization::MakeInstance))
23 Вызывает SetCameraProvider(&EditorProvider)
```

<a id="sym-598145"></a>

## FCelestialVaultEditorModule::ShutdownModule

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/CelestialVaultEditor.cpp, строка 26 · function

```
void FCelestialVaultEditorModule::ShutdownModule()
```

AST · строки 26–37

```
28 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
30   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
32   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FDaylightSavingsRule::StaticStruct()->GetFName())
35 Вызывает SetCameraProvider(nullptr)
```

<a id="sym-598146"></a>

## UCelestialVaultEditorUtilities::GetViewportCursorInformation

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/CelestialVaultEditorUtilities.cpp, строка 13 · function

```
void UCelestialVaultEditorUtilities::GetViewportCursorInformation(bool & Focused,FVector2D & ScreenLocation,FVector & WorldLocation,FVector & WorldDirection)
```

AST · строки 13–31

```
15 Записывает в Focused значение false
16 Записывает в ScreenLocation значение FVector2D(-1, -1)
17 Записывает в WorldLocation значение FVector::ZeroVector
18 Записывает в WorldDirection значение FVector::ZeroVector
20 Если (GCurrentLevelEditingViewportClient != nullptr && GCurrentLevelEditingViewportClient->Viewport->HasFocus())
22   Объявляет — FViewportCursorLocation cursorWL = GCurrentLevelEditingViewportClient->GetCursorWorldLocationFromMousePos();
24   Объявляет — FIntPoint pos = cursorWL.GetCursorPos();
25   Записывает в ScreenLocation.X значение pos.X
26   Записывает в ScreenLocation.Y значение pos.Y
27   Записывает в WorldLocation значение cursorWL.GetOrigin()
28   Записывает в WorldDirection значение cursorWL.GetDirection()
29   Записывает в Focused значение true
```

<a id="sym-598147"></a>

## UCelestialVaultEditorUtilities::ComputeTextureMeanLuminance

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/CelestialVaultEditorUtilities.cpp, строка 33 · function

```
bool UCelestialVaultEditorUtilities::ComputeTextureMeanLuminance(UTexture2D * Texture,float & OutMean)
```

AST · строки 33–113

```
35 Записывает в OutMean значение -1
37 Если (!Texture || !Texture->GetPlatformData() || Texture->GetPlatformData()->Mips.Num() == 0)
38   Возвращает false
40 Объявляет — FTexture2DMipMap& Mip = Texture->GetPlatformData()->Mips[0];
42 Объявляет — const int32 Width = Mip.SizeX;
43 Объявляет — const int32 Height = Mip.SizeY;
45 Если (Width == 0 || Height == 0)
46   Возвращает false
48 Объявляет — const EPixelFormat Format = Texture->GetPixelFormat();
49 Если (Format == PF_G8 || Format == PF_B8G8R8A8)
51   Объявляет — FByteBulkData* RawData = &Mip.BulkData;
52   Объявляет — const void* DataPtr = RawData->LockReadOnly();
53   Если (!DataPtr)
54     Возвращает false
56   Объявляет — const int64 PixelCount = static_cast<int64>(Width) * static_cast<int64>(Height);
57   Объявляет — double TotalLuminance = 0.0;
59   Объявляет — const bool bSRGB = Texture->SRGB;
60   Если (Format == PF_G8)
62     Объявляет — const uint8* Pixels = static_cast<const uint8*>(DataPtr);
64     Цикл — for (int64 i = 0; i < PixelCount; ++i)
66       Объявляет — float value = Pixels[i];
67       Объявляет — float linear;
69       Если (bSRGB)
72         Записывает в linear значение FLinearColor::FromSRGBColor(FColor(Pixels[i], Pixels[i], Pixels[i])).R
74       Иначе
76         Объявляет — constexpr float Inv255 = 1.0f / 255.0f;
77         Записывает в linear значение value * Inv255
80       Обновляет TotalLuminance операцией += с linear
83   Иначе
83     Если (Format == PF_B8G8R8A8)
85       Объявляет — const FColor* Pixels = static_cast<const FColor*>(DataPtr);
87       Цикл — for (int64 i = 0; i < PixelCount; ++i)
89         Объявляет — FLinearColor linear;
91         Если (bSRGB)
94           Записывает в linear значение FLinearColor(Pixels[i])
96         Иначе
98           Записывает в linear значение Pixels[i].ReinterpretAsLinear()
102         Объявляет — double Lum = 0.2126 * linear.R + 0.7152 * linear.G + 0.0722 * linear.B;
103         Обновляет TotalLuminance операцией += с Lum
107   Вызывает RawData->Unlock()
108   Записывает в OutMean значение static_cast<float>(TotalLuminance / static_cast<double>(PixelCount))
109   Возвращает true
112 Возвращает false
```

<a id="sym-598148"></a>

## CelestialVault_RADEC::RunTest

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/CelestialVaultTests.cpp, строка 10 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (CelestialVault_RADEC,"CelestialVault.RADEC",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool CelestialVault_RADEC::RunTest(const FString & Parameters)
```

AST · строки 10–390

```
14 Операция — struct FRADECCase { float Latitude; float Longitude; double JulianDate; double ExpectedRAJ2000Degrees; double ExpectedDecJ2000Degrees; double ExpectedRADegrees; double ExpectedDecDegrees; FString ToString() const { return FString::Printf(TEXT("Latitude: %f, Longitude %f, JulianDate %f"), Latitude, Longitude, JulianDate); } }
30 Операция — struct SpecificBodyCases { EVSOP87BodyType VSOP87BodyType; double RelativeErrorPercent; // relative tolerance: error must be < RelativeErrorPercent% of the expected value double AbsoluteErrorArcsec; // absolute tolerance (arcseconds): kicks in near 0 where relative is too strict TArray<FRADECCase> Cases; }
41 Объявляет — TArray<FRADECCase> SunCases = { {45, -73, 2460676.5, 281.386045464, -23.024776939, 281.758238261, -22.999649364}, {45, -73, 2460735.5, 341.814306234, -7.706069407, 342.137840036, -7.575724237}, {45, -73, 2460796.5, 38.111756702, 14.97700725, 38.453710472, 15.087523803}, {45, -73, 2460857.5, 99.883001289, 23.12308771, 100.264279309, 23.100965929}, {45, -73, 2460919.5, 160.105053936, 8.389039907, 160.437009702, 8.257125123}, {45, -73, 2460980.5, 216.087553478, -14.325153653, 216.434981067, -14.44103282}, {45, -73, 2461041.5, 281.103856289, -23.044495936, 281.492843884, -23.018689028}, {45, -73, 2461100.5, 341.57325084, -7.803296621, 341.911469983, -7.667175362}, {45, -73, 2461161.5, 37.865835881, 14.898248512, 38.222740304, 15.013856167}, {45, -73, 2461222.5, 99.614445723, 23.139620443, 100.012549675, 23.116780572}, {45, -73, 2461284.5, 159.868969929, 8.48347413, 160.215486056, 8.345908207}, {45, -73, 2461345.5, 215.833322363, -14.241169997, 216.195673401, -14.362153929}, {45, -73, 2461406.5, 280.818176215, -23.064569911, 281.223916725, -23.037938031}, {-34, 151, 2460676.5, 281.389003106, -23.022793189, 281.761278352, -22.997620694}, {-34, 151, 2460735.5, 341.817115933, -7.703277044, 342.140724957, -7.572916434}, {-34, 151, 2460796.5, 38.114431464, 14.980557375, 38.456479336, 15.091045295}, {-34, 151, 2460857.5, 99.885852585, 23.126740913, 100.267228937, 23.104574039}, {-34, 151, 2460919.5, 160.107693727, 8.392383495, 160.439735332, 8.260452611}, {-34, 151, 2460980.5, 216.090123328, -14.322773922, 216.437641116, -14.438627027}, {-34, 151, 2461041.5, 281.106813473, -23.042514072, 281.495883319, -23.016661915}, {-34, 151, 2461100.5, 341.576062044, -7.800508026, 341.914356246, -7.664371052}, {-34, 151, 2461161.5, 37.868510015, 14.901797321, 38.225508778, 15.017376297}, {-34, 151, 2461222.5, 99.61729643, 23.143274608, 100.015499201, 23.120389323}, {-34, 151, 2461284.5, 159.871610738, 8.486820359, 160.218212794, 8.349238075}, {-34, 151, 2461345.5, 215.835891123, -14.238786257, 216.198332224, -14.359744095}, {-34, 151, 2461406.5, 280.821132669, -23.062590093, 281.226955237, -23.035912641} };
71 Объявляет — TArray<FRADECCase> MoonCases = { {45, -73, 2460676.5, 295.550065639, -26.51230532, 295.927202574, -26.455095983}, {45, -73, 2460735.5, 353.514048429, -3.551922632, 353.832756801, -3.415063666}, {45, -73, 2460796.5, 83.876266205, 28.033491408, 84.270931777, 28.050736742}, {45, -73, 2460857.5, 169.35359541, 3.984104255, 169.681173507, 3.845367211}, {45, -73, 2460919.5, 254.647315986, -28.870225506, 255.053915622, -28.910833615}, {45, -73, 2460980.5, 338.736609293, -10.760909902, 339.081138338, -10.6265078}, {45, -73, 2461041.5, 63.996073633, 25.95014798, 64.39915318, 26.016496377}, {45, -73, 2461100.5, 132.450211142, 20.132070571, 132.832441864, 20.03344587}, {45, -73, 2461161.5, 209.087022844, -16.823867898, 209.452500529, -16.955395741}, {45, -73, 2461222.5, 292.708450583, -25.853336092, 293.122591602, -25.796509556}, {45, -73, 2461284.5, 22.20780749, 13.014707786, 22.568272303, 13.154965913}, {45, -73, 2461345.5, 120.013311159, 22.302517965, 120.413916386, 22.228326227}, {45, -73, 2461406.5, 200.771229642, -14.157829304, 201.131860586, -14.298963907}, {-34, 151, 2460676.5, 296.934791708, -25.683302772, 297.309111593, -25.623047945}, {-34, 151, 2460735.5, 354.821687985, -2.308336389, 355.139971852, -2.171070119}, {-34, 151, 2460796.5, 85.492190175, 29.083747564, 85.890473689, 29.097099188}, {-34, 151, 2460857.5, 170.503832089, 5.100761189, 170.831756617, 4.961581974}, {-34, 151, 2460919.5, 255.514251444, -27.361146396, 255.916449084, -27.399486143}, {-34, 151, 2460980.5, 339.033496391, -9.325215012, 339.376400489, -9.190400865}, {-34, 151, 2461041.5, 63.640354929, 26.468106165, 64.044554413, 26.535312125}, {-34, 151, 2461100.5, 131.871847173, 20.834368828, 132.255851191, 20.736920983}, {-34, 151, 2461161.5, 208.234139776, -15.441890914, 208.597092266, -15.574474162}, {-34, 151, 2461222.5, 291.450810483, -24.571639361, 291.861650914, -24.517971035}, {-34, 151, 2461284.5, 20.792794444, 14.196570564, 21.153693255, 14.338107425}, {-34, 151, 2461345.5, 118.81639891, 23.785680852, 119.221892979, 23.714138022}, {-34, 151, 2461406.5, 200.077876949, -13.292262924, 200.437446402, -13.434117874} };
101 Объявляет — TArray<FRADECCase> MercuryCases = { {45, -73, 2460676.5, 258.701014892, -21.913687369, 259.070322426, -21.942479019}, {45, -73, 2460735.5, 356.180203886, -1.406127045, 356.498165327, -1.268527823}, {45, -73, 2460796.5, 15.076036878, 3.313005896, 15.397836546, 3.447883771}, {45, -73, 2460857.5, 127.240303874, 19.62854359, 127.603259053, 19.545251021}, {45, -73, 2460919.5, 149.447687516, 14.031099884, 149.790727404, 13.910637168}, {45, -73, 2460980.5, 239.344215428, -23.411512087, 239.723596534, -23.485822225}, {45, -73, 2461041.5, 268.12988567, -23.995778853, 268.522801319, -24.002204405}, {45, -73, 2461100.5, 350.994560562, -0.30064899, 351.326518202, -0.158464807}, {45, -73, 2461161.5, 24.444390399, 8.105111636, 24.78641071, 8.237964373}, {45, -73, 2461222.5, 117.321369044, 18.512926451, 117.701705926, 18.447150224}, {45, -73, 2461284.5, 164.315669782, 8.38759616, 164.66053524, 8.2463861}, {45, -73, 2461345.5, 223.3539276, -18.193055818, 223.727684714, -18.301860008}, {45, -73, 2461406.5, 280.50067475, -24.808595678, 280.911823191, -24.782794479}, {-34, 151, 2460676.5, 258.702522778, -21.912212556, 259.071948008, -21.940978965}, {-34, 151, 2460735.5, 356.183076167, -1.403394864, 356.501087326, -1.265792415}, {-34, 151, 2460796.5, 15.077543936, 3.316292796, 15.39946052, 3.45116636}, {-34, 151, 2460857.5, 127.24438019, 19.632115713, 127.607370534, 19.548773837}, {-34, 151, 2460919.5, 149.449514774, 14.034080435, 149.792659912, 13.913596309}, {-34, 151, 2460980.5, 239.34784024, -23.4091524, 239.727268596, -23.483407817}, {-34, 151, 2461041.5, 268.131558021, -23.994564231, 268.524580916, -24.000954569}, {-34, 151, 2461100.5, 350.998904025, -0.296303876, 351.330919986, -0.154117408}, {-34, 151, 2461161.5, 24.446004081, 8.107876647, 24.788132727, 8.24071724}, {-34, 151, 2461222.5, 117.326899818, 18.518372466, 117.707299048, 18.452546576}, {-34, 151, 2461284.5, 164.317729625, 8.390024548, 164.662672096, 8.248798356}, {-34, 151, 2461345.5, 223.358209924, -18.189752589, 223.732044492, -18.298517604}, {-34, 151, 2461406.5, 280.502711282, -24.807318094, 280.913945742, -24.781471152} };
131 Объявляет — TArray<FRADECCase> VenusCases = { {45, -73, 2460676.5, 330.058978942, -13.707094935, 330.392867308, -13.588919093}, {45, -73, 2460735.5, 6.947739333, 10.302144032, 7.268453398, 10.44000749}, {45, -73, 2460796.5, 359.384771101, 0.924797056, 359.705300047, 1.064026023}, {45, -73, 2460857.5, 53.965358635, 16.614169177, 54.322618377, 16.698664674}, {45, -73, 2460919.5, 129.637001686, 18.588172479, 129.99937902, 18.499597432}, {45, -73, 2460980.5, 201.087304178, -7.278852528, 201.42026434, -7.412105644}, {45, -73, 2461041.5, 279.664412844, -23.645478598, 280.05538195, -23.62322685}, {45, -73, 2461100.5, 353.973989131, -4.085763061, 354.307134948, -3.942574394}, {45, -73, 2461161.5, 65.995289329, 22.512813351, 66.38423237, 22.573651475}, {45, -73, 2461222.5, 142.817846972, 16.55352469, 143.18226491, 16.437712863}, {45, -73, 2461284.5, 199.804000711, -12.013178538, 200.154497946, -12.153127061}, {45, -73, 2461345.5, 202.160581736, -14.52892252, 202.515476298, -14.666589513}, {45, -73, 2461406.5, 231.601317442, -15.274568033, 231.978114084, -15.369021848}, {-34, 151, 2460676.5, 330.06370795, -13.70295336, 330.397569245, -13.58474196}, {-34, 151, 2460735.5, 6.957836126, 10.311388212, 7.27858562, 10.449227258}, {-34, 151, 2460796.5, 359.386056042, 0.931664222, 359.706709561, 1.070892443}, {-34, 151, 2460857.5, 53.965633699, 16.618383374, 54.323034646, 16.702875376}, {-34, 151, 2460919.5, 129.63786726, 18.591096585, 130.000376999, 18.502506774}, {-34, 151, 2460980.5, 201.08839478, -7.277206706, 201.421464503, -7.410450739}, {-34, 151, 2461041.5, 279.666084864, -23.644374619, 280.057142082, -23.622080645}, {-34, 151, 2461100.5, 353.975895714, -4.083973116, 354.309095112, -3.940775961}, {-34, 151, 2461161.5, 65.997835732, 22.515010118, 66.386817728, 22.575795107}, {-34, 151, 2461222.5, 142.821322512, 16.556305109, 143.185735739, 16.440452172}, {-34, 151, 2461284.5, 199.810433209, -12.007777548, 200.160931415, -12.147693609}, {-34, 151, 2461345.5, 202.167293255, -14.520980824, 202.522295804, -14.658624963}, {-34, 151, 2461406.5, 231.601394536, -15.271440957, 231.978315877, -15.365894426} };
160 Объявляет — TArray<FRADECCase> MarsCases = { {45, -73, 2460676.5, 124.752130317, 23.621856101, 125.128585618, 23.54266963}, {45, -73, 2460735.5, 108.712537064, 25.894286567, 109.103997935, 25.851203412}, {45, -73, 2460796.5, 128.113320974, 20.89033865, 128.48032252, 20.8052036}, {45, -73, 2460857.5, 159.492537588, 9.72721132, 159.826064785, 9.595828052}, {45, -73, 2460919.5, 194.426032143, -5.893242915, 194.755179046, -6.030825407}, {45, -73, 2460980.5, 234.729150545, -19.893715678, 235.097463156, -19.977405294}, {45, -73, 2461041.5, 283.488275413, -23.752242131, 283.878832947, -23.72061577}, {45, -73, 2461100.5, 330.928417925, -13.062337646, 331.276840705, -12.937283835}, {45, -73, 2461161.5, 15.090603999, 5.477819437, 15.428021914, 5.618480337}, {45, -73, 2461222.5, 59.125663454, 20.100295002, 59.508972175, 20.176950325}, {45, -73, 2461284.5, 104.203624574, 23.329403908, 104.606710009, 23.29474441}, {45, -73, 2461345.5, 141.196096381, 16.879620538, 141.569813206, 16.763656997}, {45, -73, 2461406.5, 162.310236775, 11.040331692, 162.670637884, 10.895064212}, {-34, 151, 2460676.5, 124.746569791, 23.625534025, 125.122998101, 23.54640737}, {-34, 151, 2460735.5, 108.712593913, 25.895735608, 109.103918052, 25.852651676}, {-34, 151, 2460796.5, 128.115057455, 20.891713175, 128.481959676, 20.806544989}, {-34, 151, 2460857.5, 159.494265726, 9.728687117, 159.827750392, 9.597282518}, {-34, 151, 2460919.5, 194.427571775, -5.89190975, 194.756732778, -6.029478031}, {-34, 151, 2460980.5, 234.730532768, -19.892736886, 235.09890366, -19.976384847}, {-34, 151, 2461041.5, 283.489529439, -23.751431609, 283.880168877, -23.719761808}, {-34, 151, 2461100.5, 330.929434872, -13.061307096, 331.277953029, -12.936233168}, {-34, 151, 2461161.5, 15.091278519, 5.479320704, 15.428812399, 5.619975742}, {-34, 151, 2461222.5, 59.125953109, 20.102229478, 59.509399976, 20.178876742}, {-34, 151, 2461284.5, 104.203389266, 23.33167139, 104.606618773, 23.297017882}, {-34, 151, 2461345.5, 141.194837151, 16.88228557, 141.568674923, 16.766341903}, {-34, 151, 2461406.5, 162.306615641, 11.0438983, 162.66706909, 10.898655857} };
190 Объявляет — TArray<FRADECCase> JupiterCases = { {45, -73, 2460676.5, 71.504233474, 21.740533712, 71.882588255, 21.787092219}, {45, -73, 2460735.5, 70.472418256, 21.822329178, 70.848194084, 21.871306593}, {45, -73, 2460796.5, 80.244647738, 22.894430445, 80.623270641, 22.920068387}, {45, -73, 2460857.5, 94.859312337, 23.231059628, 95.241508879, 23.221131946}, {45, -73, 2460919.5, 108.97774665, 22.256747445, 109.359453086, 22.2125826}, {45, -73, 2460980.5, 116.537259646, 21.283569659, 116.920954126, 21.220703674}, {45, -73, 2461041.5, 112.729769019, 22.034216083, 113.124776108, 21.978748746}, {45, -73, 2461100.5, 106.197415482, 22.947323099, 106.597860168, 22.908007483}, {45, -73, 2461161.5, 110.14383235, 22.538721957, 110.538018254, 22.490091304}, {45, -73, 2461222.5, 122.065001495, 20.619851672, 122.448692213, 20.543546726}, {45, -73, 2461284.5, 135.953015101, 17.323596706, 136.324530592, 17.218897853}, {45, -73, 2461345.5, 146.496888475, 14.187816108, 146.862473697, 14.063830396}, {45, -73, 2461406.5, 148.628512097, 13.705445176, 149.000373842, 13.575403953}, {-34, 151, 2460676.5, 71.503923957, 21.740924954, 71.882151442, 21.787500417}, {-34, 151, 2460735.5, 70.472892342, 21.822701318, 70.848563201, 21.871647921}, {-34, 151, 2460796.5, 80.24529337, 22.894914128, 80.623916311, 22.92050116}, {-34, 151, 2460857.5, 94.859747003, 23.231677417, 95.242042704, 23.221713223}, {-34, 151, 2460919.5, 108.977723146, 22.257472687, 109.35956851, 22.213309415}, {-34, 151, 2460980.5, 116.536631685, 21.284309133, 116.920407544, 21.221481853}, {-34, 151, 2461041.5, 112.728987709, 22.034740641, 113.123931586, 21.979316928}, {-34, 151, 2461100.5, 106.197458277, 22.947644546, 106.597766387, 22.908326222}, {-34, 151, 2461161.5, 110.144416122, 22.53911313, 110.538532743, 22.490439414}, {-34, 151, 2461222.5, 122.065572062, 20.620375698, 122.449304421, 20.544027063}, {-34, 151, 2461284.5, 135.953265947, 17.324222082, 136.324902555, 17.21950669}, {-34, 151, 2461345.5, 146.496618751, 14.188498823, 146.862324408, 14.064526107}, {-34, 151, 2461406.5, 148.62773939, 13.70611726, 148.999620203, 13.576106579} };
220 Объявляет — TArray<FRADECCase> SaturnCases = { {45, -73, 2460676.5, 346.193302806, -8.050496356, 346.516315545, -7.916945615}, {45, -73, 2460735.5, 351.880411724, -5.582861784, 352.200104882, -5.446606235}, {45, -73, 2460796.5, 358.500986928, -2.831250853, 358.821908937, -2.691853528}, {45, -73, 2460857.5, 2.222137903, -1.474780324, 2.549998653, -1.33204677}, {45, -73, 2460919.5, 0.673546322, -2.410673703, 1.008209223, -2.265152862}, {45, -73, 2460980.5, 356.785859049, -4.077943276, 357.122205926, -3.932660525}, {45, -73, 2461041.5, 357.047017102, -3.740863773, 357.380923704, -3.59658294}, {45, -73, 2461100.5, 2.096879466, -1.41381077, 2.429009973, -1.269567422}, {45, -73, 2461161.5, 8.922711402, 1.484106401, 9.257459525, 1.628004407}, {45, -73, 2461222.5, 13.63962989, 3.252364079, 13.982543899, 3.397009509}, {45, -73, 2461284.5, 13.270042469, 2.805805178, 13.619855137, 2.953632262}, {45, -73, 2461345.5, 9.237158706, 1.060598365, 9.588152406, 1.211034063}, {45, -73, 2461406.5, 8.272343096, 0.896636004, 8.621269095, 1.046433615}, {-34, 151, 2460676.5, 346.193621799, -8.050172484, 346.51658057, -7.91660566}, {-34, 151, 2460735.5, 351.880704822, -5.582587057, 352.200457007, -5.446320736}, {-34, 151, 2460796.5, 358.501038887, -2.830968292, 358.822086332, -2.691570068}, {-34, 151, 2460857.5, 2.221863668, -1.47445847, 2.549810055, -1.331727107}, {-34, 151, 2460919.5, 0.673166094, -2.41031103, 1.007785136, -2.264794911}, {-34, 151, 2460980.5, 356.785819259, -4.07756691, 357.12203957, -3.932285013}, {-34, 151, 2461041.5, 357.04730844, -3.740534543, 357.381140464, -3.596247185}, {-34, 151, 2461100.5, 2.09719922, -1.4135176, 2.429367286, -1.269271579}, {-34, 151, 2461161.5, 8.922823983, 1.48441338, 9.257691836, 1.628310127}, {-34, 151, 2461222.5, 13.639414062, 3.252705007, 13.982431163, 3.397354939}, {-34, 151, 2461284.5, 13.269639873, 2.806159539, 13.619436384, 2.953993313}, {-34, 151, 2461345.5, 9.237029455, 1.06095003, 9.587902937, 1.211386644}, {-34, 151, 2461406.5, 8.272594443, 0.896958746, 8.621427259, 1.04675473} };
249 Объявляет — TArray<FRADECCase> UranusCases = { {45, -73, 2460676.5, 50.958842926, 18.346349986, 51.318825303, 18.436480328}, {45, -73, 2460735.5, 50.956594042, 18.367050045, 51.313555154, 18.456730273}, {45, -73, 2460796.5, 53.700098475, 19.03511698, 54.05800871, 19.119029312}, {45, -73, 2460857.5, 57.196313179, 19.805126797, 57.561966164, 19.882926551}, {45, -73, 2460919.5, 59.003541739, 20.169385163, 59.378963968, 20.245164321}, {45, -73, 2460980.5, 57.774044699, 19.923983813, 58.155234999, 20.003682483}, {45, -73, 2461041.5, 55.356337996, 19.424577722, 55.737204005, 19.509579435}, {45, -73, 2461100.5, 55.130638675, 19.393555365, 55.508521079, 19.478653132}, {45, -73, 2461161.5, 57.762102328, 19.967560853, 58.140317539, 20.046555292}, {45, -73, 2461222.5, 61.3433689, 20.666467347, 61.729034996, 20.738191542}, {45, -73, 2461284.5, 63.384130701, 21.0266425, 63.779545996, 21.095279318}, {45, -73, 2461345.5, 62.344686655, 20.850502341, 62.746536253, 20.922613596}, {45, -73, 2461406.5, 59.850875075, 20.404145378, 60.252879078, 20.482288495}, {-34, 151, 2460676.5, 50.958844129, 18.346446255, 51.318693008, 18.436576314}, {-34, 151, 2460735.5, 50.956751986, 18.367168621, 51.313643708, 18.456814299}, {-34, 151, 2460796.5, 53.700259837, 19.03528346, 54.058229257, 19.119158127}, {-34, 151, 2460857.5, 57.196336334, 19.805327359, 57.562123533, 19.883121474}, {-34, 151, 2460919.5, 59.00339039, 20.169572466, 59.378896493, 20.245386448}, {-34, 151, 2460980.5, 57.773860934, 19.924113786, 58.154998258, 20.00385272}, {-34, 151, 2461041.5, 55.356323202, 19.424670434, 55.737055222, 19.509675319}, {-34, 151, 2461100.5, 55.130790635, 19.393668517, 55.508594573, 19.478731701}, {-34, 151, 2461161.5, 57.76227081, 19.967724375, 58.140536269, 20.046678043}, {-34, 151, 2461222.5, 61.343406076, 20.666668927, 61.72920544, 20.738383817}, {-34, 151, 2461284.5, 63.383988665, 21.026834374, 63.77949674, 21.095505011}, {-34, 151, 2461345.5, 62.344495378, 20.850635745, 62.746302422, 20.922790424}, {-34, 151, 2461406.5, 59.850843649, 20.404235312, 60.252714134, 20.482385448} };
278 Объявляет — TArray<FRADECCase> NeptuneCases = { {45, -73, 2460676.5, 357.71216588, -2.392439984, 358.031688446, -2.254080454}, {45, -73, 2460735.5, 359.167991657, -1.736844271, 359.485909405, -1.598844141}, {45, -73, 2460796.5, 1.192750699, -0.87507635, 1.513216448, -0.735692422}, {45, -73, 2460857.5, 2.190625167, -0.493740773, 2.518549968, -0.351100833}, {45, -73, 2460919.5, 1.458579764, -0.858962655, 1.79317016, -0.713503712}, {45, -73, 2460980.5, 0.01761989, -1.483934501, 0.353506435, -1.338125072}, {45, -73, 2461041.5, 359.743997579, -1.563440181, 0.077642097, -1.418669373}, {45, -73, 2461100.5, 1.145398107, -0.928077552, 1.477557192, -0.783779112}, {45, -73, 2461161.5, 3.180066345, -0.060552763, 3.514560624, 0.084785784}, {45, -73, 2461222.5, 4.244408411, 0.348534061, 4.586370055, 0.496975551}, {45, -73, 2461284.5, 3.576510811, 0.00953862, 3.925162416, 0.160911002}, {45, -73, 2461345.5, 2.124410674, -0.621217264, 2.474530064, -0.469230717}, {45, -73, 2461406.5, 1.776313758, -0.731732851, 2.124201953, -0.580757931}, {-34, 151, 2460676.5, 357.712259273, -2.392335187, 358.031706669, -2.253971614}, {-34, 151, 2460735.5, 359.168097684, -1.736745618, 359.486059641, -1.598742162}, {-34, 151, 2460796.5, 1.192773389, -0.874977422, 1.513363432, -0.735593175}, {-34, 151, 2460857.5, 2.1905386, -0.493637817, 2.518548918, -0.350998456}, {-34, 151, 2460919.5, 1.458466232, -0.858855894, 1.793014396, -0.713398443}, {-34, 151, 2460980.5, 0.01760119, -1.483826061, 0.353362411, -1.338017088}, {-34, 151, 2461041.5, 359.744088264, -1.56333606, 0.077653644, -1.418562783}, {-34, 151, 2461100.5, 1.145505624, -0.927978166, 1.477704261, -0.783678078}, {-34, 151, 2461161.5, 3.180093342, -0.060452288, 3.514710832, 0.084886206}, {-34, 151, 2461222.5, 4.244325178, 0.348638087, 4.586376047, 0.497080362}, {-34, 151, 2461284.5, 3.576395753, 0.009644747, 3.925010117, 0.161017478}, {-34, 151, 2461345.5, 2.124387088, -0.621110471, 2.474382116, -0.469124122}, {-34, 151, 2461406.5, 1.7764016, -0.731629542, 2.124206803, -0.580653645} };
308 Объявляет — TArray<SpecificBodyCases> AllTestCases = { // Body RelErr% AbsErr" Cases {EVSOP87BodyType::Sun, 0.1, 2.0, SunCases}, {EVSOP87BodyType::Moon, 0.1, 2.0, MoonCases}, {EVSOP87BodyType::Mercury, 0.1, 2.0, MercuryCases}, {EVSOP87BodyType::Venus, 0.1, 2.0, VenusCases}, {EVSOP87BodyType::Mars, 0.1, 2.0, MarsCases}, {EVSOP87BodyType::Jupiter, 0.1, 2.0, JupiterCases}, {EVSOP87BodyType::Saturn, 0.1, 2.0, SaturnCases}, {EVSOP87BodyType::Uranus, 0.1, 2.0, UranusCases}, {EVSOP87BodyType::Neptune, 0.1, 2.0, NeptuneCases} };
321 Объявляет — bool success = true;
323 Перебор — for (SpecificBodyCases BodyCases : AllTestCases)
326   Объявляет — double AverageErrorArcsec = 0.0;
327   Объявляет — double MaxErrorArcsec = 0.0;
328   Объявляет — int SampleCount = 0;
333   Объявляет — const double AbsTolDeg = BodyCases.AbsoluteErrorArcsec / 3600.0;
334   Объявляет — const double RelTolFactor = BodyCases.RelativeErrorPercent / 100.0;
337   Объявляет — FString BodyName = FString("Unknown");
338   Если (UEnum* EnumClass = StaticEnum<EVSOP87BodyType>())
340     Записывает в BodyName значение EnumClass->GetNameStringByValue(static_cast<int64>(BodyCases.VSOP87BodyType))
344   Объявляет — auto CheckAngle = [&](const FRADECCase& TheCase, double Computed, double Expected, const TCHAR* Label) { double AbsErrDeg = FMath::Abs(Computed - Expected); double ToleranceDeg = FMath::Max(AbsTolDeg, FMath::Abs(Expected) * RelTolFactor); double AbsErrArcsec = AbsErrDeg * 3600.0; double TolArcsec = ToleranceDeg * 3600.0; ++SampleCount; AverageErrorArcsec += (AbsErrArcsec - AverageErrorArcsec) / SampleCount; MaxErrorArcsec = FMath::Max(MaxErrorArcsec, AbsErrArcsec); if (AbsErrDeg > ToleranceDeg) { AddError(FString::Printf(TEXT("Case failed: %s error %.4f\" (tolerance %.4f\") - Body = %s, Case = %s"), Label, AbsErrArcsec, TolArcsec, *BodyName, *TheCase.ToString())); success = false; } };
364   Перебор — for (FRADECCase Case : BodyCases.Cases)
367     Объявляет — double RAJ2000Hours = 0.0;
368     Объявляет — double DECJ2000Degrees = 0.0;
369     Объявляет — double RAGeocentricHours = 0.0;
370     Объявляет — double DECGeocentricDegrees = 0.0;
371     Объявляет — double RAHours = 0.0;
372     Объявляет — double DECDegrees = 0.0;
373     Объявляет — double DistanceBodyToEarthAU = 0.0;
374     Объявляет — double DistanceBodyToSunAU = 0.0;
375     Объявляет — double DistanceEarthToSunAU = 0.0;
377     Вызывает UCelestialMaths::GetBodyCelestialCoordinatesAU(Case.JulianDate, BodyCases.VSOP87BodyType, Case.Latitude, Case.Longitude, false, false, RAJ2000Hours, DECJ2000Degrees, RAHours, DECDegrees, RAGeocentricHours, DECGeocentricDegrees, DistanceBodyToEarthAU, DistanceBodyToSunAU, DistanceEarthToSunAU)
379     Вызывает CheckAngle(Case, RAJ2000Hours * 15.0, Case.ExpectedRAJ2000Degrees, TEXT("RAJ2000"))
380     Вызывает CheckAngle(Case, DECJ2000Degrees, Case.ExpectedDecJ2000Degrees, TEXT("DECJ2000"))
381     Вызывает CheckAngle(Case, RAHours * 15.0, Case.ExpectedRADegrees, TEXT("RA at Date"))
382     Вызывает CheckAngle(Case, DECDegrees, Case.ExpectedDecDegrees, TEXT("DEC at Date"))
385   Вызывает AddInfo(FString::Printf(TEXT("RA/DEC Precision Test for %s — avg %.4f\", max %.4f\" (abs tol %.1f\", rel tol %.2f%%)"), *BodyName, AverageErrorArcsec, MaxErrorArcsec, BodyCases.AbsoluteErrorArcsec, BodyCases.RelativeErrorPercent))
389 Возвращает success
```

<a id="sym-598149"></a>

## CelestialVault_RADEC::RunTest::FRADECCase::ToString

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/CelestialVaultTests.cpp, строка 24 · function

```
FString CelestialVault_RADEC::RunTest::FRADECCase::ToString() const
```

AST · строки 24–27

```
26 Возвращает FString::Printf(TEXT("Latitude: %f, Longitude %f, JulianDate %f"), Latitude, Longitude, JulianDate)
```

<a id="sym-598150"></a>

## CelestialVault_RADEC::RunTest::__anon1e39fd820102

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/CelestialVaultTests.cpp, строка 345 · function

```
CelestialVault_RADEC::RunTest::__anon1e39fd820102(const FRADECCase& TheCase, double Computed, double Expected, const TCHAR* Label)
```

Лямбда AST · строки 345–362

```
344 Захват лямбды — [&]
346 Объявляет — double AbsErrDeg = FMath::Abs(Computed - Expected);
347 Объявляет — double ToleranceDeg = FMath::Max(AbsTolDeg, FMath::Abs(Expected) * RelTolFactor);
349 Объявляет — double AbsErrArcsec = AbsErrDeg * 3600.0;
350 Объявляет — double TolArcsec = ToleranceDeg * 3600.0;
352 Операция — ++SampleCount
353 Обновляет AverageErrorArcsec операцией += с (AbsErrArcsec - AverageErrorArcsec) / SampleCount
354 Записывает в MaxErrorArcsec значение FMath::Max(MaxErrorArcsec, AbsErrArcsec)
356 Если (AbsErrDeg > ToleranceDeg)
358   Вызывает AddError(FString::Printf(TEXT("Case failed: %s error %.4f\" (tolerance %.4f\") - Body = %s, Case = %s"), Label, AbsErrArcsec, TolArcsec, *BodyName, *TheCase.ToString()))
360   Записывает в success значение false
```

<a id="sym-598151"></a>

## FDaylightSavingsCustomization::CustomizeHeader

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/DaylightSavingsCustomization.cpp, строка 14 · function

```
void FDaylightSavingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 14–72

```
17 Объявляет — TSharedRef<IPropertyHandle> LocalHandle = PropertyHandle;
19 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.f) [ SNew(STextBlock) .Text_Lambda([LocalHandle]() { void* RawData = nullptr; if (LocalHandle->GetValueData(RawData) == FPropertyAccess::Success && RawData) { const FDaylightSavingsRule* DaylightSavingsRule = static_cast<const FDaylightSavingsRule*>(RawData); FString Caption = UDaylightSavings::ToString(*DaylightSavingsRule); // Specific to Celestial Vault // Ideally, we would like to display the date, but we need a "Year" property in the parent object. // And we also need to know the hemisphere, in case we are in the south hemisphere, and the End Date is on the next year! TOptional<FNeededDaylightSavingsValues> CelestialVaultValues = TryGetNeededDaylightSavingsValuesFromOuter(LocalHandle); if (CelestialVaultValues.IsSet()) { int YearToUse = CelestialVaultValues.GetValue().Year; if (CelestialVaultValues.GetValue().Mode == EDaylightSavingsMode::SouthernHemisphere || (CelestialVaultValues.GetValue().Mode == EDaylightSavingsMode::Automatic && CelestialVaultValues.GetValue().Latitude < 0 )) { // We are in the south hemisphere. But we need to increase the year only for the DaylightSavingsEndDay Property! if (FProperty* DaylightSavingsRuleProp = LocalHandle->GetProperty()) { const FName DaylightSavingsRulePropName = DaylightSavingsRuleProp->GetFName(); if (DaylightSavingsRulePropName == "DaylightSavingsEnd") { YearToUse++; } } } FDateTime Day = UDaylightSavings::ToDate(*DaylightSavingsRule, YearToUse); Caption += Day.ToFormattedString(TEXT(" : (%d %b %Y)")); } return FText::FromString(Caption); } // In case of multi selection return FText(); }) .Font(IDetailLayoutBuilder::GetDetailFontItalic()) ]
```

<a id="sym-598152"></a>

## FDaylightSavingsCustomization::CustomizeHeader::__anon0aba41d70102

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/DaylightSavingsCustomization.cpp, строка 29 · function

```
FDaylightSavingsCustomization::CustomizeHeader::__anon0aba41d70102()
```

Лямбда AST · строки 29–69

```
28 Захват лямбды — [LocalHandle]
30 Объявляет — void* RawData = nullptr;
31 Если (LocalHandle->GetValueData(RawData) == FPropertyAccess::Success && RawData)
33   Объявляет — const FDaylightSavingsRule* DaylightSavingsRule = static_cast<const FDaylightSavingsRule*>(RawData);
35   Объявляет — FString Caption = UDaylightSavings::ToString(*DaylightSavingsRule);
41   Объявляет — TOptional<FNeededDaylightSavingsValues> CelestialVaultValues = TryGetNeededDaylightSavingsValuesFromOuter(LocalHandle);
42   Если (CelestialVaultValues.IsSet())
44     Объявляет — int YearToUse = CelestialVaultValues.GetValue().Year;
46     Если (CelestialVaultValues.GetValue().Mode == EDaylightSavingsMode::SouthernHemisphere || (CelestialVaultValues.GetValue().Mode == EDaylightSavingsMode::Automatic && CelestialVaultValues.GetValue().Latitude < 0 ))
50       Если (FProperty* DaylightSavingsRuleProp = LocalHandle->GetProperty())
52         Объявляет — const FName DaylightSavingsRulePropName = DaylightSavingsRuleProp->GetFName();
53         Если (DaylightSavingsRulePropName == "DaylightSavingsEnd")
55           Операция — YearToUse++
60     Объявляет — FDateTime Day = UDaylightSavings::ToDate(*DaylightSavingsRule, YearToUse);
61     Обновляет Caption операцией += с Day.ToFormattedString(TEXT(" : (%d %b %Y)"))
64   Возвращает FText::FromString(Caption)
68 Возвращает FText()
```

<a id="sym-598153"></a>

## FDaylightSavingsCustomization::CustomizeChildren

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/DaylightSavingsCustomization.cpp, строка 74 · function

```
void FDaylightSavingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 74–84

```
77 Объявляет — uint32 NumChildren = 0;
78 Вызывает PropertyHandle->GetNumChildren(NumChildren)
80 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
82   Вызывает ChildBuilder.AddProperty(PropertyHandle->GetChildHandle(ChildIndex).ToSharedRef())
```

<a id="sym-598154"></a>

## FDaylightSavingsCustomization::MakeInstance

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/DaylightSavingsCustomization.cpp, строка 86 · function

```
TSharedRef<IPropertyTypeCustomization> FDaylightSavingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDaylightSavingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает MakeShareable(new FDaylightSavingsCustomization)
```

<a id="sym-598155"></a>

## FDaylightSavingsCustomization::TryGetNeededDaylightSavingsValuesFromOuter

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/DaylightSavingsCustomization.cpp, строка 91 · function

```
TOptional<FNeededDaylightSavingsValues> FDaylightSavingsCustomization::TryGetNeededDaylightSavingsValuesFromOuter(const TSharedRef<IPropertyHandle> & PropertyHandle)
```

AST · строки 91–109

```
93 Объявляет — TArray<UObject*> Outers;
94 Вызывает PropertyHandle->GetOuterObjects(Outers)
96 Объявляет — UObject* Outer = Outers.Num() > 0 ? Outers[0] : nullptr;
97 Если (Outer)
99   Объявляет — FNeededDaylightSavingsValues Values;
101   Если (ReadInt32Property(Outer, TEXT("Year"), Values.Year) && ReadDaylightSavingsModeProperty(Outer, TEXT("DaylightSavingsMode"), Values.Mode) && ReadDoubleProperty(Outer, TEXT("Latitude"), Values.Latitude))
105     Возвращает Values
108 Возвращает {}
```

<a id="sym-598156"></a>

## FDaylightSavingsCustomization::ReadInt32Property

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/DaylightSavingsCustomization.cpp, строка 111 · function

```
bool FDaylightSavingsCustomization::ReadInt32Property(UObject * Object,FName PropertyName,int32 & Out)
```

AST · строки 111–127

```
113 Если (Object)
116   Если (FProperty* Property = Object->GetClass()->FindPropertyByName(PropertyName))
119     Если (const FIntProperty* IntProperty = CastField<FIntProperty>(Property))
121       Записывает в Out значение IntProperty->GetPropertyValue_InContainer(Object)
122       Возвращает true
126 Возвращает false
```

<a id="sym-598157"></a>

## FDaylightSavingsCustomization::ReadDoubleProperty

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/DaylightSavingsCustomization.cpp, строка 129 · function

```
bool FDaylightSavingsCustomization::ReadDoubleProperty(UObject * Object,FName PropertyName,double & Out)
```

AST · строки 129–150

```
131 Если (Object)
134   Если (FProperty* Property = Object->GetClass()->FindPropertyByName(PropertyName))
137     Если (const FDoubleProperty* DoubleProperty = CastField<FDoubleProperty>(Property))
139       Записывает в Out значение DoubleProperty->GetPropertyValue_InContainer(Object)
140       Возвращает true
142     Если (const FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property))
144       Записывает в Out значение static_cast<double>(FloatProperty->GetPropertyValue_InContainer(Object))
145       Возвращает true
149 Возвращает false
```

<a id="sym-598158"></a>

## FDaylightSavingsCustomization::ReadDaylightSavingsModeProperty

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/DaylightSavingsCustomization.cpp, строка 152 · function

```
bool FDaylightSavingsCustomization::ReadDaylightSavingsModeProperty(UObject * Object,FName PropertyName,EDaylightSavingsMode & Out)
```

AST · строки 152–170

```
154 Если (Object)
157   Если (FProperty* Property = Object->GetClass()->FindPropertyByName(PropertyName))
160     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
162       Объявляет — const void* ValuePtr = EnumProperty->ContainerPtrToValuePtr<void>(Object);
163       Объявляет — int64 Raw = EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(ValuePtr);
164       Записывает в Out значение static_cast<EDaylightSavingsMode>(Raw)
165       Возвращает true
169 Возвращает false
```

<a id="sym-598159"></a>

## FEditorViewportCameraProvider::GetCamera

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Private/EditorViewportCameraProvider.cpp, строка 9 · function

```
bool FEditorViewportCameraProvider::GetCamera(FVector & OutLocation,FRotator & OutRotation) const
```

AST · строки 9–26

```
11 Если (!GEditor)
11   Возвращает false
14 Если (GEditor->GetPIEWorldContext())
16   Объявляет — static FRuntimeCameraProvider DefaultProvider;
18   Возвращает DefaultProvider.GetCamera(OutLocation, OutRotation)
21 Если (UUnrealEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>())
23   Возвращает EditorSubsystem->GetLevelViewportCameraInfo(OutLocation, OutRotation)
25 Возвращает false
```

<a id="sym-598160"></a>

## FCelestialVaultEditorModule::StartupModule

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Public/CelestialVaultEditor.h, строка 13 · prototype

```
void FCelestialVaultEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0599.md#sym-598144)

<a id="sym-598161"></a>

## FCelestialVaultEditorModule::ShutdownModule

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Public/CelestialVaultEditor.h, строка 14 · prototype

```
void FCelestialVaultEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0599.md#sym-598145)

<a id="sym-598162"></a>

## UCelestialVaultEditorUtilities::GetViewportCursorInformation

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Public/CelestialVaultEditorUtilities.h, строка 27 · prototype

```
void UCelestialVaultEditorUtilities::GetViewportCursorInformation(bool & Focused,FVector2D & ScreenLocation,FVector & WorldLocation,FVector & WorldDirection)
```

[Разбор связанной реализации](symbols-0599.md#sym-598146)

Комментарий исходника

```
Retrieve information about the viewport under the mouse cursor.

@param	Focused			If the Level editor not are in focus it will return false.
@param	ScreenLocation	Viewport-Space position of cursor.
@param	WorldLocation	Location of viewport origin (camera) in world space.
@param	WorldDirection	Direction of viewport (camera) in world space.
```

<a id="sym-598163"></a>

## UCelestialVaultEditorUtilities::ComputeTextureMeanLuminance

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Public/CelestialVaultEditorUtilities.h, строка 30 · prototype

```
bool UCelestialVaultEditorUtilities::ComputeTextureMeanLuminance(UTexture2D * Texture,float & OutMean)
```

[Разбор связанной реализации](symbols-0599.md#sym-598147)

<a id="sym-598164"></a>

## FDaylightSavingsCustomization::CustomizeHeader

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Public/DaylightSavingsCustomization.h, строка 24 · prototype

```
void FDaylightSavingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0599.md#sym-598151)

Комментарий исходника

```
Inherited from IPropertyTypeCustomization
```

<a id="sym-598165"></a>

## FDaylightSavingsCustomization::CustomizeChildren

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Public/DaylightSavingsCustomization.h, строка 25 · prototype

```
void FDaylightSavingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0599.md#sym-598153)

<a id="sym-598166"></a>

## FDaylightSavingsCustomization::MakeInstance

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Public/DaylightSavingsCustomization.h, строка 29 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDaylightSavingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0599.md#sym-598154)

Комментарий исходника

```
Utility function to create an instance of the Property Customization.
```

<a id="sym-598167"></a>

## FDaylightSavingsCustomization::TryGetNeededDaylightSavingsValuesFromOuter

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Public/DaylightSavingsCustomization.h, строка 32 · prototype

```
TOptional<FNeededDaylightSavingsValues> FDaylightSavingsCustomization::TryGetNeededDaylightSavingsValuesFromOuter(const TSharedRef<IPropertyHandle> & PropertyHandle)
```

[Разбор связанной реализации](symbols-0599.md#sym-598155)

<a id="sym-598168"></a>

## FDaylightSavingsCustomization::ReadInt32Property

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Public/DaylightSavingsCustomization.h, строка 33 · prototype

```
bool FDaylightSavingsCustomization::ReadInt32Property(UObject * Object,FName PropertyName,int32 & Out)
```

[Разбор связанной реализации](symbols-0599.md#sym-598156)

<a id="sym-598169"></a>

## FDaylightSavingsCustomization::ReadDoubleProperty

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Public/DaylightSavingsCustomization.h, строка 34 · prototype

```
bool FDaylightSavingsCustomization::ReadDoubleProperty(UObject * Object,FName PropertyName,double & Out)
```

[Разбор связанной реализации](symbols-0599.md#sym-598157)

<a id="sym-598170"></a>

## FDaylightSavingsCustomization::ReadDaylightSavingsModeProperty

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Public/DaylightSavingsCustomization.h, строка 35 · prototype

```
bool FDaylightSavingsCustomization::ReadDaylightSavingsModeProperty(UObject * Object,FName PropertyName,EDaylightSavingsMode & Out)
```

[Разбор связанной реализации](symbols-0599.md#sym-598158)

<a id="sym-598171"></a>

## FEditorViewportCameraProvider::GetCamera

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/Public/EditorViewportCameraProvider.h, строка 10 · prototype

```
bool FEditorViewportCameraProvider::GetCamera(FVector & OutLocation,FRotator & OutRotation) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598159)

<a id="sym-598172"></a>

## FChunkDownloader::CheckFileSha1Hash

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 30 · function

```
bool FChunkDownloader::CheckFileSha1Hash(const FString & FullPathOnDisk,const FString & Sha1HashStr)
```

AST · строки 30–87

```
32 Объявляет — IFileHandle* FilePtr = IPlatformFile::GetPlatformPhysical().OpenRead(*FullPathOnDisk);
33 Если (FilePtr == nullptr)
35   Вызывает UE_LOGF(LogChunkDownloader, Error, "Unable to open %ls for hash verify.", *FullPathOnDisk)
36   Возвращает false
40 Объявляет — FSHA1 HashContext;
44 Объявляет — static const int64 FILE_BUFFER_SIZE = 64 * 1024;
45 Объявляет — uint8 Buffer[FILE_BUFFER_SIZE];
46 Объявляет — int64 FileSize = FilePtr->Size();
47 Цикл — for (int64 Pointer = 0; Pointer<FileSize;)
50   Объявляет — int64 SizeToRead = FileSize - Pointer;
51   Если (SizeToRead > FILE_BUFFER_SIZE)
53     Записывает в SizeToRead значение FILE_BUFFER_SIZE
57   Если (!FilePtr->Read(Buffer, SizeToRead))
59     Вызывает UE_LOGF(LogChunkDownloader, Error, "Read error while validating '%ls' at offset %lld.", *FullPathOnDisk, Pointer)
62     Операция — delete FilePtr
63     Возвращает false
65   Обновляет Pointer операцией += с SizeToRead
68   Вызывает HashContext.Update(Buffer, SizeToRead)
72 Операция — delete FilePtr
76 Вызывает HashContext.Final()
77 Объявляет — uint8 FinalHash[FSHA1::DigestSize];
78 Вызывает HashContext.GetHash(FinalHash)
81 Объявляет — FString LocalHashStr = TEXT("SHA1:");
82 Цикл — for (int Idx = 0; Idx < 20; Idx++)
84   Обновляет LocalHashStr операцией += с FString::Printf(TEXT("%02X"), FinalHash[Idx])
86 Возвращает Sha1HashStr == LocalHashStr
```

<a id="sym-598173"></a>

## WriteStringAsUtf8TextFile

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 89 · function

```
bool WriteStringAsUtf8TextFile(const FString & FileText,const FString & FilePath)
```

AST · строки 89–118

```
92 Объявляет — FTCHARToUTF8 PakFileUtf8(*FileText);
95 Объявляет — bool bSuccess = false;
96 Объявляет — IFileHandle* ManifestFile = IPlatformFile::GetPlatformPhysical().OpenWrite(*FilePath);
97 Если (ManifestFile != nullptr)
100   Если (ManifestFile->Write(reinterpret_cast<const uint8*>(PakFileUtf8.Get()), PakFileUtf8.Length()))
102     Вызывает UE_LOGF(LogChunkDownloader, Log, "Wrote to %ls", *FilePath)
103     Записывает в bSuccess значение true
105   Иначе
107     Вызывает UE_LOGF(LogChunkDownloader, Error, "Write error writing to %ls", *FilePath)
111   Операция — delete ManifestFile
113 Иначе
115   Вызывает UE_LOGF(LogChunkDownloader, Error, "Unable open %ls for writing.", *FilePath)
117 Возвращает bSuccess
```

<a id="sym-598174"></a>

## FChunkDownloader::FMultiCallback::FMultiCallback

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 125 · function

```
FChunkDownloader::FMultiCallback::FMultiCallback(const FCallback & Callback)
```

AST · строки 125–149

```
126 Инициализирует — : OuterCallback(Callback)
128 Записывает в IndividualCb значение [this](bool bSuccess) { // update stats --NumPending; if (bSuccess) ++NumSucceeded; else ++NumFailed; // if we're the last one, trigger the outer callback if (NumPending <= 0) { check(NumPending == 0); if (OuterCallback) { OuterCallback(NumFailed <= 0); } // done with this delete this; } }
```

<a id="sym-598175"></a>

## FChunkDownloader::FMultiCallback::FMultiCallback::__anoncadf7ec30102

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 128 · function

```
FChunkDownloader::FMultiCallback::FMultiCallback::__anoncadf7ec30102(bool bSuccess)
```

Лямбда AST · строки 128–148

```
128 Захват лямбды — [this]
130 Операция — --NumPending
131 Если (bSuccess)
132   Операция — ++NumSucceeded
133 Иначе
134   Операция — ++NumFailed
137 Если (NumPending <= 0)
139   Вызывает check(NumPending == 0)
140   Если (OuterCallback)
142     Вызывает OuterCallback(NumFailed <= 0)
146   Операция — delete this
```

<a id="sym-598176"></a>

## FChunkDownloader::FMultiCallback::AddPending

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 151 · function

```
const FCallback & FChunkDownloader::FMultiCallback::AddPending()
```

Границы Ctags · строки 151–155

```
153 Операция — ++NumPending
154 Возвращает IndividualCb
```

<a id="sym-598177"></a>

## FChunkDownloader::FMultiCallback::GetNumPending

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 157 · function

```
int FChunkDownloader::FMultiCallback::GetNumPending() const
```

AST · строки 157–157

```
157 Возвращает NumPending
```

<a id="sym-598178"></a>

## FChunkDownloader::FMultiCallback::Abort

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 159 · function

```
void FChunkDownloader::FMultiCallback::Abort()
```

AST · строки 159–163

```
161 Вызывает check(NumPending == 0)
162 Операция — delete this
```

<a id="sym-598179"></a>

## FChunkDownloader::FMultiCallback::~FMultiCallback

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 166 · function

```
FChunkDownloader::FMultiCallback::~FMultiCallback()
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-598180"></a>

## FChunkDownloader::FPakMountWork::DoWork

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 182 · function

```
void FChunkDownloader::FPakMountWork::DoWork()
```

AST · строки 182–218

```
185 Если (FCoreDelegates::MountPak.IsBound())
187   Объявляет — uint32 PakReadOrder = PakFiles.Num();
188   Перебор — for (const TSharedRef<FPakFile>& PakFile : PakFiles)
190     Объявляет — FString FullPathOnDisk = (PakFile->bIsEmbedded ? EmbeddedFolder : CacheFolder) / PakFile->Entry.FileName;
191     Объявляет — IPakFile* MountedPak = FCoreDelegates::MountPak.Execute(FullPathOnDisk, PakReadOrder);
193     Ветка препроцессора — #if !UE_BUILD_SHIPPING
194       Если (!MountedPak)
197         Объявляет — FString SandboxedPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FullPathOnDisk);
198         Записывает в MountedPak значение FCoreDelegates::MountPak.Execute(SandboxedPath, PakReadOrder)
202     Если (MountedPak)
205       Вызывает MountedPakFiles.Add(PakFile)
206       Операция — --PakReadOrder
208     Иначе
210       Вызывает UE_LOGF(LogChunkDownloader, Error, "Unable to mount %ls from chunk %d (mount operation failed)", *FullPathOnDisk, ChunkId)
214 Иначе
216   Вызывает UE_LOGF(LogChunkDownloader, Error, "Unable to mount chunk %d (no FCoreDelegates::MountPak bound)", ChunkId)
```

<a id="sym-598181"></a>

## FChunkDownloader::FPakMountWork::GetStatId

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 220 · function

```
TStatId FChunkDownloader::FPakMountWork::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPakMountWork, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPakMountWork, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-598182"></a>

## FChunkDownloader::FChunkDownloader

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 247 · function

```
FChunkDownloader::FChunkDownloader()
```

AST · строки 247–249

```
248 Пустое тело функции.
```

<a id="sym-598183"></a>

## FChunkDownloader::~FChunkDownloader

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 251 · function

```
FChunkDownloader::~FChunkDownloader()
```

AST · строки 251–255

```
254 Вызывает check(PakFiles.Num() <= 0)
```

<a id="sym-598184"></a>

## ParseManifest

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 257 · function

```
TArray<FPakFileEntry> ParseManifest(const FString & ManifestPath,TMap<FString,FString> * Properties=nullptr)
```

AST с фрагментами · строки 257–400

```
259 Объявляет — int32 ExpectedEntries = -1;
260 Объявляет — TArray<FPakFileEntry> Entries;
261 Объявляет — IFileHandle* ManifestFile = IPlatformFile::GetPlatformPhysical().OpenRead(*ManifestPath);
262 Если (ManifestFile != nullptr)
264   Объявляет — const uint64 FileSize = ManifestFile->Size();
265   Если (FileSize > 0)
267     Вызывает UE_LOGF(LogChunkDownloader, Log, "Found manifest at %ls", *ManifestPath)
270     Объявляет — char* FileBuffer = new char[FileSize + 8];
271     Если (ManifestFile->Read((uint8*)FileBuffer, FileSize))
273       Записывает в FileBuffer[FileSize] значение '\0'
276       Объявляет — char NameBuffer[512] = { 0 };
277       Объявляет — uint64 FinalFileLen = 0;
278       Объявляет — char VersionBuffer[512] = { 0 };
279       Объявляет — int32 ChunkId = -1;
280       Объявляет — char RelativeUrl[2048] = { 0 };
283       Объявляет — uint64 LineNum = 0;
284       Объявляет — uint64 NextLineStart = 0;
285       Цикл с условием — while (NextLineStart < FileSize)
287         Объявляет — uint64 LineStart = NextLineStart;
288         Операция — ++LineNum
291         Объявляет — uint64 LineEnd = LineStart;
292         Цикл с условием — while (LineEnd < FileSize && FileBuffer[LineEnd] != '\n' && FileBuffer[LineEnd] != '\r')
294           Операция — ++LineEnd
298         Записывает в NextLineStart значение LineEnd + 1
299         Цикл с условием — while (NextLineStart < FileSize && (FileBuffer[NextLineStart] == '\n' || FileBuffer[NextLineStart] == '\r'))
301           Операция — ++NextLineStart
305         Если (FileBuffer[LineStart] == '$')
308           Объявляет — char* NameStart = &FileBuffer[LineStart+1];
309           Объявляет — char* NameEnd = FCStringAnsi::Strstr(NameStart, " = ");
310           Если (NameEnd != nullptr)
312             Объявляет — char* ValueStart = NameEnd + 3;
313             Объявляет — char* ValueEnd = &FileBuffer[LineEnd];
314             Записывает в *NameEnd значение '\0'
315             Записывает в *ValueEnd значение '\0'
317             Объявляет — FString Name = FUTF8ToTCHAR(NameStart, NameEnd-NameStart + 1).Get();
318             Объявляет — FString Value = FUTF8ToTCHAR(ValueStart, ValueEnd-ValueStart + 1).Get();
319             Если (Properties != nullptr)
321               Вызывает Properties->Add(Name,Value)
324             Если (Name == TEXT("NUM_ENTRIES"))
326               Записывает в ExpectedEntries значение FCString::Atoi(*Value)
329           Переходит к следующей итерации — continue;
333         Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_MICROSOFT
334           Если (!ensure(sscanf_s(&FileBuffer[LineStart], "%511[^\t]\t%llu\t%511[^\t]\t%d\t%2047[^\r\n]", NameBuffer, (int)sizeof(NameBuffer), &FinalFileLen, VersionBuffer, (int)sizeof(VersionBuffer), &ChunkId, RelativeUrl, (int)sizeof(RelativeUrl) ) == 5))
342             Если (!ensure(sscanf(&FileBuffer[LineStart], "%511[^\t]\t%llu\t%511[^\t]\t%d\t%2047[^\r\n]", NameBuffer, &FinalFileLen, VersionBuffer, &ChunkId, RelativeUrl ) == 5))
351               Вызывает UE_LOG(LogChunkDownloader, Error, TEXT("Manifest parse error at %s:%" UINT64_FMT), *ManifestPath, LineNum)
352               Переходит к следующей итерации — continue;
356           Объявляет — FPakFileEntry Entry;
357           Записывает в Entry.FileName значение UTF8_TO_TCHAR(NameBuffer)
358           Записывает в Entry.FileSize значение FinalFileLen
359           Записывает в Entry.FileVersion значение UTF8_TO_TCHAR(VersionBuffer)
360           Если (ChunkId >= 0)
362             Записывает в Entry.ChunkId значение ChunkId
363             Записывает в Entry.RelativeUrl значение UTF8_TO_TCHAR(RelativeUrl)
365           Вызывает Entries.Add(Entry)
369       Операция — delete[] FileBuffer
371     Иначе
373       Вызывает UE_LOGF(LogChunkDownloader, Error, "Read error loading manifest at %ls", *ManifestPath)
376   Иначе
378     Вызывает UE_LOGF(LogChunkDownloader, Log, "Empty manifest found at %ls", *ManifestPath)
382   Операция — delete ManifestFile
384 Иначе
386   Вызывает UE_LOGF(LogChunkDownloader, Log, "No manifest found at %ls", *ManifestPath)
389 Если (ExpectedEntries >= 0 && ExpectedEntries != Entries.Num())
391   Вызывает UE_LOGF(LogChunkDownloader, Error, "Corrupt manifest at %ls (expected %d entries, got %d)", *ManifestPath, ExpectedEntries, Entries.Num())
392   Вызывает Entries.Empty()
393   Если (Properties != nullptr)
395     Вызывает Properties->Empty()
399 Возвращает Entries
```

<a id="sym-598185"></a>

## FChunkDownloader::Initialize

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 402 · function

```
void FChunkDownloader::Initialize(const FString & InPlatformName,int32 TargetDownloadsInFlightIn)
```

AST · строки 402–504

```
404 Вызывает check(PakFiles.Num() == 0)
405 Вызывает check(!InPlatformName.IsEmpty())
406 Вызывает UE_LOGF(LogChunkDownloader, Display, "Initializing with platform='%ls'", *InPlatformName)
408 Вызывает FPlatformMisc::AddAdditionalRootDirectory(FPaths::Combine(*FPaths::ProjectPersistentDownloadDir(), TEXT("pakcache")))
411 Записывает в PlatformName значение InPlatformName
414 Записывает в TargetDownloadsInFlight значение TargetDownloadsInFlightIn
415 Вызывает check(TargetDownloadsInFlight >= 1)
418 Записывает в CacheFolder значение FPaths::ProjectPersistentDownloadDir() / TEXT("PakCache/")
419 Записывает в EmbeddedFolder значение FPaths::ProjectContentDir() / TEXT("EmbeddedPaks/")
422 Объявляет — IFileManager& FileManager = IFileManager::Get();
423 Если (!FileManager.MakeDirectory(*CacheFolder, true))
425   Вызывает UE_LOGF(LogChunkDownloader, Error, "Unable to create cache folder at '%ls'", *CacheFolder)
429 Вызывает EmbeddedPaks.Empty()
430 Перебор — for (const FPakFileEntry& Entry : ParseManifest(EmbeddedFolder / EMBEDDED_MANIFEST))
433   Вызывает EmbeddedPaks.Add(Entry.FileName, Entry)
437 Объявляет — TArray<FString> StrayFiles;
438 Вызывает FileManager.FindFiles(StrayFiles, *CacheFolder, TEXT("*.pak"))
441 Объявляет — TArray<FPakFileEntry> LocalManifest = ParseManifest(CacheFolder / LOCAL_MANIFEST);
442 Если (LocalManifest.Num() > 0)
445   Перебор — for (const FPakFileEntry& Entry : LocalManifest)
448     Объявляет — TSharedRef<FPakFile> FileInfo = MakeShared<FPakFile>();
451     Записывает в FileInfo->Entry значение Entry
454     Объявляет — FString LocalPath = CacheFolder / Entry.FileName;
455     Объявляет — int64 SizeOnDiskInt = FileManager.FileSize(*LocalPath);
456     Если (SizeOnDiskInt > 0)
458       Записывает в FileInfo->SizeOnDisk значение (uint64)SizeOnDiskInt
459       Если (FileInfo->SizeOnDisk > Entry.FileSize)
462         Вызывает UE_LOGF(LogChunkDownloader, Warning, "Found '%ls' on disk with size larger than LocalManifest indicates", *LocalPath)
463         Записывает в bNeedsManifestSave значение true
464         Переходит к следующей итерации — continue;
468       Если (FileInfo->SizeOnDisk == Entry.FileSize)
471         Записывает в FileInfo->bIsCached значение true
475       Вызывает PakFiles.Add(Entry.FileName, FileInfo)
477     Иначе
480       Вызывает UE_LOGF(LogChunkDownloader, Log, "'%ls' appears in LocalManifest but is not on disk (not necessarily a problem)", *LocalPath)
481       Записывает в bNeedsManifestSave значение true
485     Вызывает StrayFiles.RemoveSingle(Entry.FileName)
490 Перебор — for (FString Orphan : StrayFiles)
492   Записывает в bNeedsManifestSave значение true
493   Объявляет — FString FullPathOnDisk = CacheFolder / Orphan;
494   Вызывает UE_LOGF(LogChunkDownloader, Log, "Deleting orphaned file '%ls'", *FullPathOnDisk)
495   Если (!ensure(FileManager.Delete(*FullPathOnDisk)))
498     Вызывает UE_LOGF(LogChunkDownloader, Error, "Unable to delete '%ls'", *FullPathOnDisk)
503 Вызывает SaveLocalManifest(false)
```

<a id="sym-598186"></a>

## FChunkDownloader::LoadCachedBuild

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 506 · function

```
bool FChunkDownloader::LoadCachedBuild(const FString & DeploymentName)
```

AST · строки 506–520

```
509 Объявляет — TMap<FString, FString> CachedManifestProps;
510 Объявляет — TArray<FPakFileEntry> CachedManifest = ParseManifest(CacheFolder / CACHED_BUILD_MANIFEST, &CachedManifestProps);
511 Объявляет — const FString* BuildId = CachedManifestProps.Find(BUILD_ID_KEY);
512 Если (BuildId == nullptr || BuildId->IsEmpty())
514   Возвращает false
517 Вызывает SetContentBuildId(DeploymentName, *BuildId)
518 Вызывает LoadManifest(CachedManifest)
519 Возвращает true
```

<a id="sym-598187"></a>

## FChunkDownloader::SetContentBuildId

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 522 · function

```
void FChunkDownloader::SetContentBuildId(const FString & DeploymentName,const FString & NewContentBuildId)
```

AST · строки 522–553

```
525 Записывает в ContentBuildId значение NewContentBuildId
526 Записывает в LastDeploymentName значение DeploymentName
527 Вызывает UE_LOGF(LogChunkDownloader, Display, "Deployment = %ls, ContentBuildId = %ls", *DeploymentName, *ContentBuildId)
530 Объявляет — TArray<FString> CdnBaseUrls;
531 Объявляет — FString ConfigSectionName = FString::Printf(TEXT("/Script/Plugins.ChunkDownloader %s"), *DeploymentName);
532 Вызывает GConfig->GetArray(*ConfigSectionName, TEXT("CdnBaseUrls"), CdnBaseUrls, GGameIni)
533 Если (CdnBaseUrls.Num() <= 0)
536   Вызывает GConfig->GetArray(TEXT("/Script/Plugins.ChunkDownloader"), TEXT("CdnBaseUrls"), CdnBaseUrls, GGameIni)
537   Если (CdnBaseUrls.Num() <= 0)
539     Вызывает UE_LOGF(LogChunkDownloader, Warning, "No CDN base URLs configured in [%ls]. Chunk downloading will only be able to use embedded cache.", *ConfigSectionName)
544 Вызывает BuildBaseUrls.Empty()
545 Цикл — for (int32 i=0,n=CdnBaseUrls.Num();i<n;++i)
547   Объявляет — const FString& BaseUrl = CdnBaseUrls[i];
548   Вызывает check(!BaseUrl.IsEmpty())
549   Объявляет — FString BuildUrl = BaseUrl / ContentBuildId;
550   Вызывает UE_LOGF(LogChunkDownloader, Display, "ContentBaseUrl[%d] = %ls", i, *BuildUrl)
551   Вызывает BuildBaseUrls.Add(BuildUrl)
```

<a id="sym-598188"></a>

## FChunkDownloader::UpdateBuild

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 555 · function

```
void FChunkDownloader::UpdateBuild(const FString & DeploymentName,const FString & ContentBuildIdIn,const FCallback & Callback)
```

AST · строки 555–574

```
557 Вызывает check(!ContentBuildIdIn.IsEmpty())
560 Если (ContentBuildIdIn == ContentBuildId && LastDeploymentName == DeploymentName)
562   Вызывает ExecuteNextTick(Callback, true)
563   Завершает вызов без значения
565 Вызывает SetContentBuildId(DeploymentName, ContentBuildIdIn)
568 Вызывает check(!UpdateBuildCallback)
569 Вызывает check(Callback)
570 Записывает в UpdateBuildCallback значение Callback
573 Вызывает TryLoadBuildManifest(0)
```

<a id="sym-598189"></a>

## FChunkDownloader::Finalize

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 576 · function

```
void FChunkDownloader::Finalize()
```

AST · строки 576–645

```
578 Вызывает UE_LOGF(LogChunkDownloader, Display, "Finalizing.")
581 Вызывает WaitForMounts()
584 Вызывает ensure(UpdateMountTasks(0.0f) == false)
587 Перебор — for (const auto& It : PakFiles)
589   Объявляет — const TSharedRef<FPakFile>& File = It.Value;
590   Если (File->Download.IsValid())
592     Вызывает CancelDownload(File, false)
597 Перебор — for (const auto& It : Chunks)
599   Объявляет — const TSharedRef<FChunk>& Chunk = It.Value;
600   Если (Chunk->bIsMounted)
603     Цикл — for (int32 i=Chunk->PakFiles.Num()-1;i >= 0; --i)
605       Объявляет — const TSharedRef<FPakFile>& PakFile = Chunk->PakFiles[i];
606       Вызывает UnmountPakFile(PakFile)
610     Записывает в Chunk->bIsMounted значение false
615 Вызывает PakFiles.Empty()
616 Вызывает Chunks.Empty()
619 Если (ManifestRequest.IsValid())
621   Вызывает ManifestRequest->CancelRequest()
622   Вызывает ManifestRequest.Reset()
626 Если (PostLoadCallbacks.Num() > 0)
628   Объявляет — TArray<FCallback> Callbacks = MoveTemp(PostLoadCallbacks);
629   Вызывает PostLoadCallbacks.Empty()
630   Перебор — for (const auto& Callback : Callbacks)
632     Вызывает ExecuteNextTick(Callback, false)
637 Если (UpdateBuildCallback)
639   Объявляет — FCallback Callback = MoveTemp(UpdateBuildCallback);
640   Вызывает ExecuteNextTick(Callback, false)
644 Вызывает ContentBuildId.Empty()
```

<a id="sym-598190"></a>

## FChunkDownloader::SaveLocalManifest

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 647 · function

```
void FChunkDownloader::SaveLocalManifest(bool bForce)
```

AST · строки 647–685

```
649 Если (bForce || bNeedsManifestSave)
652   Объявляет — int32 NumEntries = 0;
653   Перебор — for (const auto& It : PakFiles)
655     Если (!It.Value->bIsEmbedded)
657       Если (It.Value->SizeOnDisk > 0 || It.Value->Download.IsValid())
659         Операция — ++NumEntries
663   Объявляет — FString PakFileText = FString::Printf(TEXT("$NUM_ENTRIES = %d\n"), NumEntries);
664   Перебор — for (const auto& It : PakFiles)
666     Если (!It.Value->bIsEmbedded)
668       Если (It.Value->SizeOnDisk > 0 || It.Value->Download.IsValid())
671         Объявляет — const FPakFileEntry& PakFile = It.Value->Entry;
672         Обновляет PakFileText операцией += с FString::Printf(TEXT("%s\t%llu\t%s\t-1\t/\n"), *PakFile.FileName, PakFile.FileSize, *PakFile.FileVersion)
678   Объявляет — FString ManifestPath = CacheFolder / LOCAL_MANIFEST;
679   Если (WriteStringAsUtf8TextFile(PakFileText, ManifestPath))
682     Записывает в bNeedsManifestSave значение false
```

<a id="sym-598191"></a>

## FChunkDownloader::WaitForMounts

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 687 · function

```
void FChunkDownloader::WaitForMounts()
```

AST · строки 687–715

```
689 Объявляет — bool bWaiting = false;
691 Перебор — for (const auto& It : Chunks)
693   Объявляет — const TSharedRef<FChunk>& Chunk = It.Value;
694   Если (Chunk->MountTask != nullptr)
696     Если (!bWaiting)
698       Вызывает UE_LOGF(LogChunkDownloader, Display, "Waiting for chunk mounts to complete...")
699       Записывает в bWaiting значение true
703     Вызывает Chunk->MountTask->EnsureCompletion(true)
706     Вызывает CompleteMountTask(*Chunk)
707     Вызывает check(Chunk->MountTask == nullptr)
711 Если (bWaiting)
713   Вызывает UE_LOGF(LogChunkDownloader, Display, "...chunk mounts finished.")
```

<a id="sym-598192"></a>

## FChunkDownloader::CancelDownload

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 717 · function

```
void FChunkDownloader::CancelDownload(const TSharedRef<FPakFile> & PakFile,bool bResult)
```

AST · строки 717–725

```
719 Если (PakFile->Download.IsValid())
722   Вызывает PakFile->Download->Cancel(bResult)
723   Вызывает check(!PakFile->Download.IsValid())
```

<a id="sym-598193"></a>

## FChunkDownloader::UnmountPakFile

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 727 · function

```
void FChunkDownloader::UnmountPakFile(const TSharedRef<FPakFile> & PakFile)
```

AST · строки 727–751

```
730 Если (PakFile->bIsMounted)
733   Если (ensure(FCoreDelegates::OnUnmountPak.IsBound()))
735     Объявляет — FString FullPathOnDisk = (PakFile->bIsEmbedded ? EmbeddedFolder : CacheFolder) / PakFile->Entry.FileName;
736     Если (ensure(FCoreDelegates::OnUnmountPak.Execute(FullPathOnDisk)))
739       Записывает в PakFile->bIsMounted значение false
741     Иначе
743       Вызывает UE_LOGF(LogChunkDownloader, Error, "Unable to unmount %ls", *FullPathOnDisk)
746   Иначе
748     Вызывает UE_LOGF(LogChunkDownloader, Error, "Unable to unmount %ls because no OnUnmountPak is bound", *PakFile->Entry.FileName)
```

<a id="sym-598194"></a>

## FChunkDownloader::GetChunkStatus

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 753 · function

```
FChunkDownloader::EChunkStatus FChunkDownloader::GetChunkStatus(int32 ChunkId) const
```

AST · строки 753–807

```
756 Объявляет — const TSharedRef<FChunk>* ChunkPtr = Chunks.Find(ChunkId);
757 Если (ChunkPtr == nullptr)
759   Возвращает EChunkStatus::Unknown
761 Объявляет — const FChunk& Chunk = **ChunkPtr;
764 Если (!ensure(Chunk.PakFiles.Num() > 0))
766   Возвращает EChunkStatus::Unknown
770 Если (Chunk.bIsMounted)
772   Возвращает EChunkStatus::Mounted
776 Объявляет — int32 NumPaks = Chunk.PakFiles.Num(), NumCached = 0, NumDownloading = 0;
777 Перебор — for (const TSharedRef<FPakFile>& PakFile : Chunk.PakFiles)
779   Если (PakFile->bIsCached)
781     Операция — ++NumCached
783   Иначе
783     Если (PakFile->Download.IsValid())
785       Операция — ++NumDownloading
789 Если (NumCached >= NumPaks)
792   Возвращает EChunkStatus::Cached
794 Иначе
794   Если (NumCached + NumDownloading >= NumPaks)
797     Возвращает EChunkStatus::Downloading
799   Иначе
799     Если (NumCached + NumDownloading > 0)
802       Возвращает EChunkStatus::Partial
806 Возвращает EChunkStatus::Remote
```

<a id="sym-598195"></a>

## FChunkDownloader::GetAllChunkIds

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 809 · function

```
void FChunkDownloader::GetAllChunkIds(TArray<int32> & OutChunkIds) const
```

Передаёт управление Chunks.GetKeys с аргументами OutChunkIds. Сам вызов записан как отдельная инструкция.

AST · строки 809–812

```
811 Вызывает Chunks.GetKeys(OutChunkIds)
```

<a id="sym-598196"></a>

## FChunkDownloader::DumpLoadedChunks

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 815 · function

```
void FChunkDownloader::DumpLoadedChunks()
```

AST · строки 815–830

```
817 Ветка препроцессора — #if !WITH_EDITOR
818   Объявляет — TSharedRef<FChunkDownloader> ChunkDownloader = FChunkDownloader::GetChecked();
820   Объявляет — TArray<int32> ChunkIdList;
821   Вызывает ChunkDownloader->GetAllChunkIds(ChunkIdList)
823   Вызывает UE_LOGF(LogChunkDownloader, Display, "Dumping loaded chunk status\n--------------------------")
824   Перебор — for (int32 ChunkId : ChunkIdList)
826     Объявляет — auto ChunkStatus = ChunkDownloader->GetChunkStatus(ChunkId);
827     Вызывает UE_LOGF(LogChunkDownloader, Display, "Chunk #%d => %ls", ChunkId, ChunkStatusToString(ChunkStatus))
```

<a id="sym-598197"></a>

## FChunkDownloader::ChunkStatusToString

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 833 · function

```
const TCHAR * FChunkDownloader::ChunkStatusToString(EChunkStatus Status)
```

AST · строки 833–845

```
835 Выбор ветви — switch (Status)
837   Ветка EChunkStatus::Mounted
837     Возвращает TEXT("Mounted")
838   Ветка EChunkStatus::Cached
838     Возвращает TEXT("Cached")
839   Ветка EChunkStatus::Downloading
839     Возвращает TEXT("Downloading")
840   Ветка EChunkStatus::Partial
840     Возвращает TEXT("Partial")
841   Ветка EChunkStatus::Remote
841     Возвращает TEXT("Remote")
842   Ветка EChunkStatus::Unknown
842     Возвращает TEXT("Unknown")
843   Ветка default
843     Возвращает TEXT("Invalid")
```

<a id="sym-598198"></a>

## FChunkDownloader::FlushCache

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 847 · function

```
int FChunkDownloader::FlushCache()
```

AST · строки 847–921

```
849 Объявляет — IFileManager& FileManager = IFileManager::Get();
852 Вызывает WaitForMounts()
854 Вызывает UE_LOGF(LogChunkDownloader, Display, "Flushing chunk caches at %ls", *CacheFolder)
855 Объявляет — int FilesDeleted = 0, FilesSkipped = 0;
856 Перебор — for (const auto& It : Chunks)
858   Объявляет — const TSharedRef<FChunk>& Chunk = It.Value;
859   Вызывает check(Chunk->MountTask == nullptr)
862   Объявляет — bool bDownloadPending = false;
863   Перебор — for (const TSharedRef<FPakFile>& PakFile : Chunk->PakFiles)
865     Если (PakFile->Download.IsValid() && !PakFile->Download->HasCompleted())
868       Записывает в bDownloadPending значение true
869       Выходит из ближайшего цикла или switch — break;
874   Если (bDownloadPending)
876     Перебор — for (const TSharedRef<FPakFile>& PakFile : Chunk->PakFiles)
878       Если (PakFile->SizeOnDisk > 0)
881         Вызывает UE_LOGF(LogChunkDownloader, Warning, "Could not flush %ls (chunk %d) due to download in progress.", *PakFile->Entry.FileName, Chunk->ChunkId)
882         Операция — ++FilesSkipped
886   Иначе
889     Перебор — for (const TSharedRef<FPakFile>& PakFile : Chunk->PakFiles)
891       Если (PakFile->SizeOnDisk > 0 && !PakFile->bIsEmbedded)
894         Объявляет — FString FullPathOnDisk = CacheFolder / PakFile->Entry.FileName;
895         Если (ensure(FileManager.Delete(*FullPathOnDisk)))
897           Вызывает UE_LOGF(LogChunkDownloader, Log, "Deleted %ls (chunk %d).", *FullPathOnDisk, Chunk->ChunkId)
898           Операция — ++FilesDeleted
901           Записывает в PakFile->bIsCached значение false
902           Записывает в PakFile->SizeOnDisk значение 0
903           Записывает в bNeedsManifestSave значение true
905         Иначе
908           Вызывает UE_LOGF(LogChunkDownloader, Error, "Unable to delete %ls", *FullPathOnDisk)
909           Операция — ++FilesSkipped
917 Вызывает SaveLocalManifest(false)
919 Вызывает UE_LOGF(LogChunkDownloader, Display, "Chunk cache flush complete. %d files deleted. %d files skipped.", FilesDeleted, FilesSkipped)
920 Возвращает FilesSkipped
```

<a id="sym-598199"></a>

## FChunkDownloader::ValidateCache

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 923 · function

```
int FChunkDownloader::ValidateCache()
```

AST · строки 923–983

```
925 Объявляет — IFileManager& FileManager = IFileManager::Get();
928 Вызывает WaitForMounts()
930 Вызывает UE_LOGF(LogChunkDownloader, Display, "Starting inline chunk validation.")
931 Объявляет — int ValidFiles = 0, InvalidFiles = 0, SkippedFiles = 0;
932 Перебор — for (const auto& It : PakFiles)
934   Объявляет — const TSharedRef<FPakFile>& PakFile = It.Value;
935   Если (PakFile->bIsCached && !PakFile->bIsEmbedded)
938     Объявляет — bool bFileIsValid = false;
939     Если (PakFile->Entry.FileVersion.StartsWith(TEXT("SHA1:")))
942       Записывает в bFileIsValid значение CheckFileSha1Hash(CacheFolder / PakFile->Entry.FileName, PakFile->Entry.FileVersion)
944     Иначе
947       Вызывает UE_LOGF(LogChunkDownloader, Warning, "Unable to validate %ls with version '%ls'.", *PakFile->Entry.FileName, *PakFile->Entry.FileVersion)
948       Операция — ++SkippedFiles
949       Переходит к следующей итерации — continue;
953     Если (bFileIsValid)
956       Вызывает UE_LOGF(LogChunkDownloader, Log, "%ls matches hash '%ls'.", *PakFile->Entry.FileName, *PakFile->Entry.FileVersion)
957       Операция — ++ValidFiles
959     Иначе
962       Вызывает UE_LOGF(LogChunkDownloader, Warning, "%ls does NOT match hash '%ls'.", *PakFile->Entry.FileName, *PakFile->Entry.FileVersion)
963       Операция — ++InvalidFiles
966       Объявляет — FString FullPathOnDisk = CacheFolder / PakFile->Entry.FileName;
967       Если (ensure(FileManager.Delete(*FullPathOnDisk)))
969         Вызывает UE_LOGF(LogChunkDownloader, Log, "Deleted invalid pak %ls (chunk %d).", *FullPathOnDisk, PakFile->Entry.ChunkId)
970         Записывает в PakFile->bIsCached значение false
971         Записывает в PakFile->SizeOnDisk значение 0
972         Записывает в bNeedsManifestSave значение true
979 Вызывает SaveLocalManifest(false)
981 Вызывает UE_LOGF(LogChunkDownloader, Display, "Chunk validation complete. %d valid, %d invalid, %d skipped", ValidFiles, InvalidFiles, SkippedFiles)
982 Возвращает InvalidFiles
```

<a id="sym-598200"></a>

## FChunkDownloader::BeginLoadingMode

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 985 · function

```
void FChunkDownloader::BeginLoadingMode(const FCallback & Callback)
```

AST · строки 985–1027

```
987 Вызывает check(Callback)
990 Если (PostLoadCallbacks.Num() > 0)
992   Вызывает UE_LOGF(LogChunkDownloader, Log, "JoinLoadingMode")
995   Вызывает PostLoadCallbacks.Add(Callback)
996   Завершает вызов без значения
1000 Вызывает UE_LOGF(LogChunkDownloader, Log, "BeginLoadingMode")
1001 Ветка препроцессора — #if PLATFORM_ANDROID || PLATFORM_IOS
1002   Вызывает FPlatformApplicationMisc::ControlScreensaver(FPlatformApplicationMisc::Disable)
1006 Записывает в LoadingModeStats.LastError значение FText()
1007 Записывает в LoadingModeStats.BytesDownloaded значение 0
1008 Записывает в LoadingModeStats.FilesDownloaded значение 0
1009 Записывает в LoadingModeStats.ChunksMounted значение 0
1010 Записывает в LoadingModeStats.LoadingStartTime значение FDateTime::UtcNow()
1011 Вызывает ComputeLoadingStats()
1014 Вызывает PostLoadCallbacks.Add(Callback)
1015 Записывает в LoadingCompleteLatch значение 0
1018 Объявляет — TWeakPtr<FChunkDownloader> WeakThisPtr = AsShared();
1019 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([WeakThisPtr](float dts) { TSharedPtr<FChunkDownloader> SharedThis = WeakThisPtr.Pin(); if (!SharedThis.IsValid() || SharedThis->PostLoadCallbacks.Num() <= 0) { return false; // stop ticking } return SharedThis->UpdateLoadingMode(); }))
```

<a id="sym-598201"></a>

## FChunkDownloader::BeginLoadingMode::__anoncadf7ec30202

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1019 · function

```
FChunkDownloader::BeginLoadingMode::__anoncadf7ec30202(float dts)
```

Лямбда AST · строки 1019–1026

```
1019 Захват лямбды — [WeakThisPtr]
1020 Объявляет — TSharedPtr<FChunkDownloader> SharedThis = WeakThisPtr.Pin();
1021 Если (!SharedThis.IsValid() || SharedThis->PostLoadCallbacks.Num() <= 0)
1023   Возвращает false
1025 Возвращает SharedThis->UpdateLoadingMode()
```

<a id="sym-598202"></a>

## FChunkDownloader::UpdateLoadingMode

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1029 · function

```
bool FChunkDownloader::UpdateLoadingMode()
```

AST · строки 1029–1069

```
1032 Вызывает ComputeLoadingStats()
1035 Если (LoadingModeStats.FilesDownloaded >= LoadingModeStats.TotalFilesToDownload && LoadingModeStats.ChunksMounted >= LoadingModeStats.TotalChunksToMount)
1040   Объявляет — static const int32 NUM_CONSECUTIVE_IDLE_FRAMES_FOR_LOADING_COMPLETION = 5;
1041   Если (++LoadingCompleteLatch >= NUM_CONSECUTIVE_IDLE_FRAMES_FOR_LOADING_COMPLETION)
1044     Вызывает UE_LOGF(LogChunkDownloader, Log, "EndLoadingMode (%d files downloaded, %d chunks mounted)", LoadingModeStats.FilesDownloaded, LoadingModeStats.ChunksMounted)
1045     Ветка препроцессора — #if PLATFORM_ANDROID || PLATFORM_IOS
1046       Вызывает FPlatformApplicationMisc::ControlScreensaver(FPlatformApplicationMisc::Enable)
1050     Объявляет — TArray<FCallback> Callbacks = MoveTemp(PostLoadCallbacks);
1051     Если (Callbacks.Num() > 0)
1053       Вызывает PostLoadCallbacks.Empty()
1054       Перебор — for (const auto& Callback : Callbacks)
1056         Вызывает Callback(LoadingModeStats.LastError.IsEmpty())
1059     Возвращает false
1062 Иначе
1065   Записывает в LoadingCompleteLatch значение 0
1068 Возвращает true
```

<a id="sym-598203"></a>

## FChunkDownloader::ComputeLoadingStats

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1071 · function

```
void FChunkDownloader::ComputeLoadingStats()
```

AST · строки 1071–1102

```
1073 Записывает в LoadingModeStats.TotalBytesToDownload значение LoadingModeStats.BytesDownloaded
1074 Записывает в LoadingModeStats.TotalFilesToDownload значение LoadingModeStats.FilesDownloaded
1075 Записывает в LoadingModeStats.TotalChunksToMount значение LoadingModeStats.ChunksMounted
1078 Перебор — for (const auto& It : Chunks)
1080   Объявляет — const TSharedRef<FChunk>& Chunk = It.Value;
1083   Если (Chunk->MountTask != nullptr)
1085     Операция — ++LoadingModeStats.TotalChunksToMount
1090 Перебор — for (const TSharedRef<FPakFile>& PakFile : DownloadRequests)
1092   Операция — ++LoadingModeStats.TotalFilesToDownload
1093   Если (PakFile->Download.IsValid())
1095     Обновляет LoadingModeStats.TotalBytesToDownload операцией += с PakFile->Entry.FileSize - PakFile->Download->GetProgress()
1097   Иначе
1099     Обновляет LoadingModeStats.TotalBytesToDownload операцией += с PakFile->Entry.FileSize
```

<a id="sym-598204"></a>

## FChunkDownloader::ExecuteNextTick

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1104 · function

```
void FChunkDownloader::ExecuteNextTick(const FCallback & Callback,bool bSuccess)
```

AST · строки 1104–1113

```
1106 Если (Callback)
1108   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([Callback, bSuccess](float dts) { Callback(bSuccess); return false; }))
```

<a id="sym-598205"></a>

## FChunkDownloader::ExecuteNextTick::__anoncadf7ec30302

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1108 · function

```
FChunkDownloader::ExecuteNextTick::__anoncadf7ec30302(float dts)
```

Лямбда AST · строки 1108–1111

```
1108 Захват лямбды — [Callback, bSuccess]
1109 Вызывает Callback(bSuccess)
1110 Возвращает false
```

<a id="sym-598206"></a>

## FChunkDownloader::TryLoadBuildManifest

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1115 · function

```
void FChunkDownloader::TryLoadBuildManifest(int TryNumber)
```

AST · строки 1115–1171

```
1118 Объявляет — TMap<FString, FString> CachedManifestProps;
1119 Объявляет — TArray<FPakFileEntry> CachedManifest = ParseManifest(CacheFolder / CACHED_BUILD_MANIFEST, &CachedManifestProps);
1122 Если (CachedManifestProps.FindOrAdd(BUILD_ID_KEY) != ContentBuildId)
1125   Если (BuildBaseUrls.Num() <= 0)
1127     Вызывает UE_LOGF(LogChunkDownloader, Error, "Unable to download build manifest. No CDN urls configured.")
1128     Записывает в LoadingModeStats.LastError значение LOCTEXT("UnableToDownloadManifest", "Unable to download build manifest. (NoCDN)")
1131     Объявляет — FCallback Callback = MoveTemp(UpdateBuildCallback);
1132     Вызывает ExecuteNextTick(Callback, false)
1133     Завершает вызов без значения
1137   Если (TryNumber <= 0)
1140     Вызывает TryDownloadBuildManifest(TryNumber)
1141     Завершает вызов без значения
1145   Объявляет — float SecondsToDelay = TryNumber * 5.0f;
1146   Если (SecondsToDelay > 60)
1148     Записывает в SecondsToDelay значение 60
1152   Вызывает UE_LOGF(LogChunkDownloader, Log, "Will re-attempt manifest download in %f seconds", SecondsToDelay)
1153   Объявляет — TWeakPtr<FChunkDownloader> WeakThisPtr = AsShared();
1154   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([WeakThisPtr, TryNumber](float Unused) { TSharedPtr<FChunkDownloader> SharedThis = WeakThisPtr.Pin(); if (SharedThis.IsValid()) { SharedThis->TryDownloadBuildManifest(TryNumber); } return false; }), SecondsToDelay)
1162   Завершает вызов без значения
1166 Вызывает LoadManifest(CachedManifest)
1169 Объявляет — FCallback Callback = MoveTemp(UpdateBuildCallback);
1170 Вызывает ExecuteNextTick(Callback, true)
```

<a id="sym-598207"></a>

## FChunkDownloader::TryLoadBuildManifest::__anoncadf7ec30402

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1154 · function

```
FChunkDownloader::TryLoadBuildManifest::__anoncadf7ec30402(float Unused)
```

Лямбда AST · строки 1154–1161

```
1154 Захват лямбды — [WeakThisPtr, TryNumber]
1155 Объявляет — TSharedPtr<FChunkDownloader> SharedThis = WeakThisPtr.Pin();
1156 Если (SharedThis.IsValid())
1158   Вызывает SharedThis->TryDownloadBuildManifest(TryNumber)
1160 Возвращает false
```

<a id="sym-598208"></a>

## FChunkDownloader::TryDownloadBuildManifest

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1173 · function

```
void FChunkDownloader::TryDownloadBuildManifest(int TryNumber)
```

AST · строки 1173–1229

```
1175 Вызывает check(BuildBaseUrls.Num() > 0)
1178 Объявляет — FString ManifestFileName = FString::Printf(TEXT("BuildManifest-%s.txt"), *PlatformName);
1179 Объявляет — FString Url = BuildBaseUrls[TryNumber % BuildBaseUrls.Num()] / ManifestFileName;
1180 Вызывает UE_LOGF(LogChunkDownloader, Log, "Downloading build manifest (attempt #%d) from %ls", TryNumber+1, *Url)
1183 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
1184 Вызывает check(!ManifestRequest.IsValid())
1185 Записывает в ManifestRequest значение HttpModule.Get().CreateRequest()
1186 Вызывает ManifestRequest->SetURL(Url)
1187 Вызывает ManifestRequest->SetVerb(TEXT("GET"))
1188 Объявляет — TWeakPtr<FChunkDownloader> WeakThisPtr = AsShared();
1189 Объявляет — FString CachedManifestFullPath = CacheFolder / CACHED_BUILD_MANIFEST;
1190 Вызывает ManifestRequest->OnProcessRequestComplete().BindLambda([WeakThisPtr, TryNumber, CachedManifestFullPath](FHttpRequestPtr HttpRequest, FHttpResponsePtr HttpResponse, bool bSuccess) { // if successful, save FText LastError; if (bSuccess && HttpResponse.IsValid()) { const int32 HttpStatus = HttpResponse->GetResponseCode(); if (EHttpResponseCodes::IsOk(HttpStatus)) { // Save the manifest to a file if (!WriteStringAsUtf8TextFile(HttpResponse->GetContentAsString(), CachedManifestFullPath)) { UE_LOGF(LogChunkDownloader, Error, "Failed to write manifest to '%ls'", *CachedManifestFullPath); LastError = FText::Format(LOCTEXT("FailedToWriteManifest", "[Try {0}] Failed to write manifest."), FText::AsNumber(TryNumber)); } } else { UE_LOGF(LogChunkDownloader, Error, "HTTP %d while downloading manifest from '%ls'", HttpStatus, *HttpRequest->GetURL()); LastError = FText::Format(LOCTEXT("ManifestHttpError_FailureCode", "[Try {0}] Manifest download failed (HTTP {1})"), FText::AsNumber(TryNumber), FText::AsNumber(HttpStatus)); } } else { UE_LOGF(LogChunkDownloader, Error, "HTTP connection issue while downloading manifest '%ls'", *HttpRequest->GetURL()); LastError = FText::Format(LOCTEXT("ManifestHttpError_Generic", "[Try {0}] Connection issues downloading manifest. Check your network connection..."), FText::AsNumber(TryNumber)); } // try to load it TSharedPtr<FChunkDownloader> SharedThis = WeakThisPtr.Pin(); if (!SharedThis.IsValid()) { UE_LOGF(LogChunkDownloader, Warning, "FChunkDownloader was destroyed while downloading manifest '%ls'", *HttpRequest->GetURL()); return; } SharedThis->ManifestRequest.Reset(); SharedThis->LoadingModeStats.LastError = LastError; // ok with this clearing the error on success SharedThis->TryLoadBuildManifest(TryNumber + 1); })
1228 Вызывает ManifestRequest->ProcessRequest()
```

<a id="sym-598209"></a>

## FChunkDownloader::TryDownloadBuildManifest::__anoncadf7ec30502

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1190 · function

```
FChunkDownloader::TryDownloadBuildManifest::__anoncadf7ec30502(FHttpRequestPtr HttpRequest, FHttpResponsePtr HttpResponse, bool bSuccess)
```

Лямбда AST · строки 1190–1227

```
1190 Захват лямбды — [WeakThisPtr, TryNumber, CachedManifestFullPath]
1192 Объявляет — FText LastError;
1193 Если (bSuccess && HttpResponse.IsValid())
1195   Объявляет — const int32 HttpStatus = HttpResponse->GetResponseCode();
1196   Если (EHttpResponseCodes::IsOk(HttpStatus))
1199     Если (!WriteStringAsUtf8TextFile(HttpResponse->GetContentAsString(), CachedManifestFullPath))
1201       Вызывает UE_LOGF(LogChunkDownloader, Error, "Failed to write manifest to '%ls'", *CachedManifestFullPath)
1202       Записывает в LastError значение FText::Format(LOCTEXT("FailedToWriteManifest", "[Try {0}] Failed to write manifest."), FText::AsNumber(TryNumber))
1205   Иначе
1207     Вызывает UE_LOGF(LogChunkDownloader, Error, "HTTP %d while downloading manifest from '%ls'", HttpStatus, *HttpRequest->GetURL())
1208     Записывает в LastError значение FText::Format(LOCTEXT("ManifestHttpError_FailureCode", "[Try {0}] Manifest download failed (HTTP {1})"), FText::AsNumber(TryNumber), FText::AsNumber(HttpStatus))
1211 Иначе
1213   Вызывает UE_LOGF(LogChunkDownloader, Error, "HTTP connection issue while downloading manifest '%ls'", *HttpRequest->GetURL())
1214   Записывает в LastError значение FText::Format(LOCTEXT("ManifestHttpError_Generic", "[Try {0}] Connection issues downloading manifest. Check your network connection..."), FText::AsNumber(TryNumber))
1218 Объявляет — TSharedPtr<FChunkDownloader> SharedThis = WeakThisPtr.Pin();
1219 Если (!SharedThis.IsValid())
1221   Вызывает UE_LOGF(LogChunkDownloader, Warning, "FChunkDownloader was destroyed while downloading manifest '%ls'", *HttpRequest->GetURL())
1222   Завершает вызов без значения
1224 Вызывает SharedThis->ManifestRequest.Reset()
1225 Записывает в SharedThis->LoadingModeStats.LastError значение LastError
1226 Вызывает SharedThis->TryLoadBuildManifest(TryNumber + 1)
```

<a id="sym-598210"></a>

## FChunkDownloader::LoadManifest

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1237 · function

```
void FChunkDownloader::LoadManifest(const TArray<FPakFileEntry> & ManifestPakFiles)
```

AST · строки 1237–1414

```
1239 Вызывает UE_LOGF(LogChunkDownloader, Display, "Beginning manifest load.")
1242 Вызывает WaitForMounts()
1245 Вызывает CollectGarbage(RF_NoFlags)
1248 Объявляет — TMap<int32,TArray<FPakFileEntry>> Manifest;
1249 Перебор — for (const FPakFileEntry& FileEntry : ManifestPakFiles)
1251   Вызывает check(FileEntry.ChunkId >= 0)
1252   Вызывает Manifest.FindOrAdd(FileEntry.ChunkId).Add(FileEntry)
1256 Объявляет — TMap<int32,TSharedRef<FChunk>> OldChunks = MoveTemp(Chunks);
1257 Объявляет — TMap<FString,TSharedRef<FPakFile>> OldPakFiles = MoveTemp(PakFiles);
1260 Объявляет — int32 NumChunks = 0, NumPaks = 0;
1261 Перебор — for (const auto& It : Manifest)
1263   Объявляет — int32 ChunkId = It.Key;
1266   Объявляет — TSharedPtr<FChunk> Chunk;
1267   Объявляет — TArray<TSharedRef<FPakFile>> PrevPakList;
1270   Объявляет — TSharedRef<FChunk>* OldChunk = OldChunks.Find(ChunkId);
1271   Если (OldChunk != nullptr)
1274     Записывает в Chunk значение *OldChunk
1275     Вызывает check(Chunk->ChunkId == ChunkId)
1278     Вызывает OldChunks.Remove(ChunkId)
1281     Записывает в PrevPakList значение MoveTemp(Chunk->PakFiles)
1283   Иначе
1286     Записывает в Chunk значение MakeShared<FChunk>()
1287     Записывает в Chunk->ChunkId значение ChunkId
1291   Вызывает Chunks.Add(Chunk->ChunkId, Chunk.ToSharedRef())
1294   Вызывает check(Chunk->PakFiles.Num() == 0)
1295   Перебор — for (const FPakFileEntry& FileEntry : It.Value)
1298     Объявляет — const TSharedRef<FPakFile>* ExistingFilePtr = OldPakFiles.Find(FileEntry.FileName);
1299     Если (ExistingFilePtr != nullptr)
1301       Объявляет — const TSharedRef<FPakFile>& ExistingFile = *ExistingFilePtr;
1302       Если (ExistingFile->Entry.FileVersion == FileEntry.FileVersion)
1305         Вызывает check(ExistingFile->Entry.FileSize == FileEntry.FileSize)
1308         Записывает в ExistingFile->Entry значение FileEntry
1309         Вызывает Chunk->PakFiles.Add(ExistingFile)
1310         Вызывает PakFiles.Add(ExistingFile->Entry.FileName, ExistingFile)
1313         Вызывает OldPakFiles.Remove(FileEntry.FileName)
1314         Переходит к следующей итерации — continue;
1319     Объявляет — TSharedRef<FPakFile> NewFile = MakeShared<FPakFile>();
1320     Записывает в NewFile->Entry значение FileEntry
1321     Вызывает Chunk->PakFiles.Add(NewFile)
1322     Вызывает PakFiles.Add(NewFile->Entry.FileName, NewFile)
1325     Объявляет — const FPakFileEntry* CachedEntry = EmbeddedPaks.Find(FileEntry.FileName);
1326     Если (CachedEntry != nullptr && CachedEntry->FileVersion == FileEntry.FileVersion)
1328       Записывает в NewFile->bIsEmbedded значение true
1329       Записывает в NewFile->bIsCached значение true
1330       Записывает в NewFile->SizeOnDisk значение CachedEntry->FileSize
1335   Вызывает UE_LOGF(LogChunkDownloader, Verbose, "Found chunk %d (%d pak files).", ChunkId, Chunk->PakFiles.Num())
1336   Операция — ++NumChunks
1337   Обновляет NumPaks операцией += с Chunk->PakFiles.Num()
1340   Вызывает check(Chunk->MountTask == nullptr)
1341   Если (Chunk->bIsMounted)
1345     Объявляет — int LongestCommonPrefix = 0;
1346     Цикл — for (int i=0;i < PrevPakList.Num() && i < Chunk->PakFiles.Num();++i,++LongestCommonPrefix)
1348       Если (Chunk->PakFiles[i]->Entry.FileVersion != PrevPakList[i]->Entry.FileVersion)
1350         Выходит из ближайшего цикла или switch — break;
1355     Если (LongestCommonPrefix != PrevPakList.Num() || LongestCommonPrefix != Chunk->PakFiles.Num())
1358       Записывает в Chunk->bIsMounted значение false
1361       Цикл — for (int i= PrevPakList.Num()-1;i>=0;--i)
1363         Вызывает UnmountPakFile(PrevPakList[i])
1368       Цикл — for (int i=Chunk->PakFiles.Num()-1;i>=0;--i)
1370         Вызывает UnmountPakFile(Chunk->PakFiles[i])
1377 Объявляет — IFileManager& FileManager = IFileManager::Get();
1378 Перебор — for (const auto& It : OldPakFiles)
1380   Объявляет — const TSharedRef<FPakFile>& File = It.Value;
1381   Вызывает UE_LOGF(LogChunkDownloader, Log, "Removing orphaned pak file %ls (was chunk %d).", *File->Entry.FileName, File->Entry.ChunkId)
1384   Если (File->Download.IsValid())
1387     Вызывает CancelDownload(File, true)
1391   Если (File->bIsMounted)
1393     Вызывает UnmountPakFile(File)
1397   Если (File->SizeOnDisk > 0 && !File->bIsEmbedded)
1399     Записывает в bNeedsManifestSave значение true
1400     Объявляет — FString FullPathOnDisk = CacheFolder / File->Entry.FileName;
1401     Если (!ensure(FileManager.Delete(*FullPathOnDisk)))
1403       Вызывает UE_LOGF(LogChunkDownloader, Error, "Failed to delete orphaned pak %ls.", *FullPathOnDisk)
1409 Вызывает SaveLocalManifest(false)
1412 Вызывает check(ManifestPakFiles.Num() == NumPaks)
1413 Вызывает UE_LOGF(LogChunkDownloader, Display, "Manifest load complete. %d chunks with %d pak files.", NumChunks, NumPaks)
```

<a id="sym-598211"></a>

## FChunkDownloader::DownloadChunkInternal

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1416 · function

```
void FChunkDownloader::DownloadChunkInternal(const FChunk & Chunk,const FCallback & Callback,int32 Priority)
```

AST · строки 1416–1454

```
1418 Вызывает UE_LOGF(LogChunkDownloader, Log, "Chunk %d download requested.", Chunk.ChunkId)
1421 Объявляет — bool bNeedsDownload = false;
1422 Перебор — for (const auto& PakFile : Chunk.PakFiles)
1424   Если (!PakFile->bIsCached)
1426     Записывает в bNeedsDownload значение true
1427     Выходит из ближайшего цикла или switch — break;
1430 Если (!bNeedsDownload)
1432   Вызывает ExecuteNextTick(Callback, true)
1433   Завершает вызов без значения
1437 Если (BuildBaseUrls.Num() <= 0)
1439   Вызывает UE_LOGF(LogChunkDownloader, Error, "Unable to download Chunk %d (no CDN urls).", Chunk.ChunkId)
1440   Вызывает ExecuteNextTick(Callback, false)
1441   Завершает вызов без значения
1445 Объявляет — FMultiCallback* MultiCallback = new FMultiCallback(Callback);
1446 Перебор — for (const auto& PakFile : Chunk.PakFiles)
1448   Если (!PakFile->bIsCached)
1450     Вызывает DownloadPakFileInternal(PakFile, MultiCallback->AddPending(), Priority)
1453 Вызывает check(MultiCallback->GetNumPending() > 0)
```

<a id="sym-598212"></a>

## FChunkDownloader::MountChunkInternal

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1456 · function

```
void FChunkDownloader::MountChunkInternal(FChunk & Chunk,const FCallback & Callback)
```

AST · строки 1456–1542

```
1458 Вызывает check(!Chunk.bIsMounted)
1461 Если (Chunk.MountTask != nullptr)
1464   Если (Callback)
1466     Вызывает Chunk.MountTask->GetTask().PostMountCallbacks.Add(Callback)
1468   Завершает вызов без значения
1472 Объявляет — bool bAllPaksCached = true;
1473 Перебор — for (const auto& PakFile : Chunk.PakFiles)
1475   Если (!PakFile->bIsCached)
1477     Записывает в bAllPaksCached значение false
1478     Выходит из ближайшего цикла или switch — break;
1482 Если (bAllPaksCached)
1485   Вызывает UE_LOGF(LogChunkDownloader, Log, "Chunk %d mount requested (%d pak sequence).", Chunk.ChunkId, Chunk.PakFiles.Num())
1488   Вызывает check(Chunk.MountTask == nullptr)
1489   Записывает в Chunk.MountTask значение new FMountTask()
1492   Объявляет — FPakMountWork& MountWork = Chunk.MountTask->GetTask();
1493   Записывает в MountWork.ChunkId значение Chunk.ChunkId
1494   Записывает в MountWork.CacheFolder значение CacheFolder
1495   Записывает в MountWork.EmbeddedFolder значение EmbeddedFolder
1496   Перебор — for (const TSharedRef<FPakFile>& PakFile : Chunk.PakFiles)
1498     Если (!PakFile->bIsMounted)
1500       Вызывает MountWork.PakFiles.Add(PakFile)
1503   Если (Callback)
1505     Вызывает MountWork.PostMountCallbacks.Add(Callback)
1509   Вызывает Chunk.MountTask->StartBackgroundTask()
1512   Если (!MountTicker.IsValid())
1514     Записывает в MountTicker значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSP(this, &FChunkDownloader::UpdateMountTasks))
1517 Иначе
1520   Объявляет — TWeakPtr<FChunkDownloader> WeakThisPtr = AsShared();
1521   Объявляет — int32 ChunkId = Chunk.ChunkId;
1522   Вызывает DownloadChunkInternal(Chunk, [WeakThisPtr, ChunkId, Callback](bool bDownloadSuccess) { // if the download failed, we can't mount if (bDownloadSuccess) { TSharedPtr<FChunkDownloader> SharedThis = WeakThisPtr.Pin(); if (SharedThis.IsValid()) { // if all chunks are downloaded, do the mount again (this will pick up any changes and continue downloading if needed) SharedThis->MountChunk(ChunkId, Callback); return; } } // if anything went wrong, fire the callback now if (Callback) { Callback(false); } }, MAX_int32)
```

<a id="sym-598213"></a>

## FChunkDownloader::MountChunkInternal::__anoncadf7ec30602

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1522 · function

```
FChunkDownloader::MountChunkInternal::__anoncadf7ec30602(bool bDownloadSuccess)
```

Лямбда AST · строки 1522–1540

```
1522 Захват лямбды — [WeakThisPtr, ChunkId, Callback]
1524 Если (bDownloadSuccess)
1526   Объявляет — TSharedPtr<FChunkDownloader> SharedThis = WeakThisPtr.Pin();
1527   Если (SharedThis.IsValid())
1530     Вызывает SharedThis->MountChunk(ChunkId, Callback)
1531     Завершает вызов без значения
1536 Если (Callback)
1538   Вызывает Callback(false)
```

<a id="sym-598214"></a>

## FChunkDownloader::DownloadPakFileInternal

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1544 · function

```
void FChunkDownloader::DownloadPakFileInternal(const TSharedRef<FPakFile> & PakFile,const FCallback & Callback,int32 Priority)
```

AST · строки 1544–1576

```
1546 Вызывает check(BuildBaseUrls.Num() > 0)
1549 Если (Priority > PakFile->Priority)
1552   Записывает в PakFile->Priority значение Priority
1556 Если (Callback)
1558   Вызывает PakFile->PostDownloadCallbacks.Add(Callback)
1562 Если (PakFile->Download.IsValid())
1565   Завершает вызов без значения
1569 Вызывает DownloadRequests.AddUnique(PakFile)
1570 Вызывает DownloadRequests.StableSort([](const TSharedRef<FPakFile>& A, const TSharedRef<FPakFile>& B) { return A->Priority < B->Priority; })
1575 Вызывает IssueDownloads()
```

<a id="sym-598215"></a>

## FChunkDownloader::DownloadPakFileInternal::__anoncadf7ec30702

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1570 · function

```
FChunkDownloader::DownloadPakFileInternal::__anoncadf7ec30702(const TSharedRef<FPakFile>& A, const TSharedRef<FPakFile>& B)
```

Лямбда AST · строки 1570–1572

```
1570 Захват лямбды — []
1571 Возвращает A->Priority < B->Priority
```

<a id="sym-598216"></a>

## FChunkDownloader::IssueDownloads

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1578 · function

```
void FChunkDownloader::IssueDownloads()
```

AST · строки 1578–1600

```
1580 Цикл — for (int32 i = 0; i < DownloadRequests.Num() && i < TargetDownloadsInFlight; ++i)
1582   Объявляет — TSharedRef<FPakFile> DownloadPakFile = DownloadRequests[i];
1583   Если (DownloadPakFile->Download.IsValid())
1586     Переходит к следующей итерации — continue;
1590   Вызывает UE_LOGF(LogChunkDownloader, Log, "Pak file %ls download requested (%ls).", *DownloadPakFile->Entry.FileName, *DownloadPakFile->Entry.RelativeUrl )
1594   Записывает в bNeedsManifestSave значение true
1597   Записывает в DownloadPakFile->Download значение MakeShared<FDownload>(AsShared(), DownloadPakFile)
1598   Вызывает DownloadPakFile->Download->Start()
```

<a id="sym-598217"></a>

## FChunkDownloader::CompleteMountTask

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1602 · function

```
void FChunkDownloader::CompleteMountTask(FChunk & Chunk)
```

AST · строки 1602–1658

```
1604 Вызывает check(Chunk.MountTask != nullptr)
1605 Вызывает check(Chunk.MountTask->IsDone())
1608 Операция — ++LoadingModeStats.ChunksMounted
1611 Объявляет — FMountTask* Mount = Chunk.MountTask;
1612 Записывает в Chunk.MountTask значение nullptr
1615 Объявляет — const FPakMountWork& MountWork = Mount->GetTask();
1618 Перебор — for (const TSharedRef<FPakFile>& PakFile : MountWork.MountedPakFiles)
1620   Записывает в PakFile->bIsMounted значение true
1624 Объявляет — bool bAllPaksMounted = true;
1625 Перебор — for (const TSharedRef<FPakFile>& PakFile : Chunk.PakFiles)
1627   Если (!PakFile->bIsMounted)
1629     Записывает в LoadingModeStats.LastError значение FText::Format(LOCTEXT("FailedToMount", "Failed to mount {0}."), FText::FromString(PakFile->Entry.FileName))
1630     Записывает в bAllPaksMounted значение false
1631     Выходит из ближайшего цикла или switch — break;
1634 Записывает в Chunk.bIsMounted значение bAllPaksMounted
1635 Если (Chunk.bIsMounted)
1637   Вызывает UE_LOGF(LogChunkDownloader, Log, "Chunk %d mount succeeded.", Chunk.ChunkId)
1639 Иначе
1641   Вызывает UE_LOGF(LogChunkDownloader, Error, "Chunk %d mount failed.", Chunk.ChunkId)
1645 Перебор — for (const FCallback& Callback : MountWork.PostMountCallbacks)
1647   Вызывает ExecuteNextTick(Callback, bAllPaksMounted)
1651 Вызывает OnChunkMounted.Broadcast(Chunk.ChunkId, bAllPaksMounted)
1654 Операция — delete Mount
1657 Вызывает ComputeLoadingStats()
```

<a id="sym-598218"></a>

## FChunkDownloader::UpdateMountTasks

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1660 · function

```
bool FChunkDownloader::UpdateMountTasks(float dts)
```

AST · строки 1660–1687

```
1662 Объявляет — bool bMountsPending = false;
1664 Перебор — for (const auto& It : Chunks)
1666   Объявляет — const TSharedRef<FChunk>& Chunk = It.Value;
1667   Если (Chunk->MountTask != nullptr)
1669     Если (Chunk->MountTask->IsDone())
1672       Вызывает CompleteMountTask(*Chunk)
1674     Иначе
1677       Записывает в bMountsPending значение true
1682 Если (!bMountsPending)
1684   Вызывает MountTicker.Reset()
1686 Возвращает bMountsPending
```

<a id="sym-598219"></a>

## FChunkDownloader::DownloadChunk

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1689 · function

```
void FChunkDownloader::DownloadChunk(int32 ChunkId,const FCallback & Callback,int32 Priority)
```

AST · строки 1689–1716

```
1692 Объявляет — TSharedRef<FChunk>* ChunkPtr = Chunks.Find(ChunkId);
1693 Если (ChunkPtr == nullptr || (*ChunkPtr)->PakFiles.Num() <= 0)
1697   Вызывает UE_LOGF(LogChunkDownloader, Warning, "Ignoring download request for chunk %d (no mapped pak files).", ChunkId)
1698   Вызывает ExecuteNextTick(Callback, true)
1699   Завершает вызов без значения
1701 Объявляет — const FChunk& Chunk = **ChunkPtr;
1704 Если (Chunk.IsCached())
1706   Вызывает ExecuteNextTick(Callback, true)
1707   Завершает вызов без значения
1711 Вызывает DownloadChunkInternal(Chunk, Callback, Priority)
1714 Вызывает SaveLocalManifest(false)
1715 Вызывает ComputeLoadingStats()
```

<a id="sym-598220"></a>

## FChunkDownloader::DownloadChunks

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1718 · function

```
void FChunkDownloader::DownloadChunks(const TArray<int32> & ChunkIds,const FCallback & Callback,int32 Priority)
```

AST · строки 1718–1771

```
1721 Объявляет — TArray<TSharedRef<FChunk>> ChunksToDownload;
1722 Перебор — for (int32 ChunkId : ChunkIds)
1724   Объявляет — TSharedRef<FChunk>* ChunkPtr = Chunks.Find(ChunkId);
1725   Если (ChunkPtr != nullptr)
1727     Объявляет — TSharedRef<FChunk>& ChunkRef = *ChunkPtr;
1728     Если (ChunkRef->PakFiles.Num() > 0)
1730       Если (!ChunkRef->IsCached())
1732         Вызывает ChunksToDownload.Add(ChunkRef)
1734       Переходит к следующей итерации — continue;
1737   Вызывает UE_LOGF(LogChunkDownloader, Warning, "Ignoring download request for chunk %d (no mapped pak files).", ChunkId)
1741 Если (ChunksToDownload.Num() <= 0)
1744   Вызывает ExecuteNextTick(Callback, true)
1745   Завершает вызов без значения
1749 Если (Callback)
1752   Объявляет — FMultiCallback* MultiCallback = new FMultiCallback(Callback);
1753   Перебор — for (const TSharedRef<FChunk>& Chunk : ChunksToDownload)
1755     Вызывает DownloadChunkInternal(*Chunk, MultiCallback->AddPending(), Priority)
1757   Вызывает check(MultiCallback->GetNumPending() > 0)
1759 Иначе
1762   Перебор — for (const TSharedRef<FChunk>& Chunk : ChunksToDownload)
1764     Вызывает DownloadChunkInternal(*Chunk, FCallback(), Priority)
1769 Вызывает SaveLocalManifest(false)
1770 Вызывает ComputeLoadingStats()
```

<a id="sym-598221"></a>

## FChunkDownloader::MountChunk

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1773 · function

```
void FChunkDownloader::MountChunk(int32 ChunkId,const FCallback & Callback)
```

AST · строки 1773–1801

```
1776 Объявляет — TSharedRef<FChunk>* ChunkPtr = Chunks.Find(ChunkId);
1777 Если (ChunkPtr == nullptr || (*ChunkPtr)->PakFiles.Num() <= 0)
1781   Вызывает UE_LOGF(LogChunkDownloader, Warning, "Ignoring mount request for chunk %d (no mapped pak files).", ChunkId)
1782   Вызывает ExecuteNextTick(Callback, true)
1783   Завершает вызов без значения
1785 Объявляет — FChunk& Chunk = **ChunkPtr;
1788 Если (Chunk.bIsMounted)
1791   Вызывает ExecuteNextTick(Callback, true)
1792   Завершает вызов без значения
1796 Вызывает MountChunkInternal(Chunk, Callback)
1799 Вызывает SaveLocalManifest(false)
1800 Вызывает ComputeLoadingStats()
```

<a id="sym-598222"></a>

## FChunkDownloader::MountChunks

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloader.cpp, строка 1803 · function

```
void FChunkDownloader::MountChunks(const TArray<int32> & ChunkIds,const FCallback & Callback)
```

AST · строки 1803–1858

```
1806 Объявляет — TArray<TSharedRef<FChunk>> ChunksToMount;
1807 Перебор — for (int32 ChunkId : ChunkIds)
1809   Объявляет — TSharedRef<FChunk>* ChunkPtr = Chunks.Find(ChunkId);
1810   Если (ChunkPtr != nullptr)
1812     Объявляет — TSharedRef<FChunk>& ChunkRef = *ChunkPtr;
1813     Если (ChunkRef->PakFiles.Num() > 0)
1815       Если (!ChunkRef->bIsMounted)
1817         Вызывает ChunksToMount.Add(ChunkRef)
1819       Переходит к следующей итерации — continue;
1822   Вызывает UE_LOGF(LogChunkDownloader, Warning, "Ignoring mount request for chunk %d (no mapped pak files).", ChunkId)
1826 Если (ChunksToMount.Num() <= 0)
1829   Вызывает ExecuteNextTick(Callback, true)
1830   Завершает вызов без значения
1834 Ветка препроцессора — #ifndef PVS_STUDIO // Build machine refuses to disable this warning
1835   Если (Callback)
1838     Объявляет — FMultiCallback* MultiCallback = new FMultiCallback(Callback);
1839     Перебор — for (const TSharedRef<FChunk>& Chunk : ChunksToMount)
1841       Вызывает MountChunkInternal(*Chunk, MultiCallback->AddPending())
1843     Вызывает check(MultiCallback->GetNumPending() > 0)
1845   Иначе
1848     Перебор — for (const TSharedRef<FChunk>& Chunk : ChunksToMount)
1850       Вызывает MountChunkInternal(*Chunk, FCallback())
1856 Вызывает SaveLocalManifest(false)
1857 Вызывает ComputeLoadingStats()
```

<a id="sym-598223"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChunkDownloader,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-598224"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogChunkDownloader)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-598225"></a>

## FChunkDownloaderPlatformWrapper::GetChunkLocation

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 15 · function

```
EChunkLocation::Type FChunkDownloaderPlatformWrapper::GetChunkLocation(uint32 ChunkID)
```

AST · строки 15–41

```
18 Если (ChunkID == 0)
20   Возвращает EChunkLocation::BestLocation
24 Если (!ChunkDownloader.IsValid())
26   Возвращает EChunkLocation::DoesNotExist
30 Выбор ветви — switch (ChunkDownloader->GetChunkStatus(ChunkID))
32   Ветка FChunkDownloader::EChunkStatus::Mounted
33     Возвращает EChunkLocation::BestLocation
34   Ветка FChunkDownloader::EChunkStatus::Remote
35   Ветка FChunkDownloader::EChunkStatus::Partial
36   Ветка FChunkDownloader::EChunkStatus::Downloading
37   Ветка FChunkDownloader::EChunkStatus::Cached
38     Возвращает EChunkLocation::NotAvailable
40 Возвращает EChunkLocation::DoesNotExist
```

<a id="sym-598226"></a>

## FChunkDownloaderPlatformWrapper::PrioritizeChunk

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 43 · function

```
bool FChunkDownloaderPlatformWrapper::PrioritizeChunk(uint32 ChunkID,EChunkPriority::Type Priority)
```

AST · строки 43–51

```
45 Если (!ChunkDownloader.IsValid())
47   Возвращает false
49 Вызывает ChunkDownloader->MountChunk(ChunkID, FChunkDownloader::FCallback())
50 Возвращает true
```

<a id="sym-598227"></a>

## FChunkDownloaderPlatformWrapper::AddChunkInstallDelegate

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 53 · function

```
FDelegateHandle FChunkDownloaderPlatformWrapper::AddChunkInstallDelegate(FPlatformChunkInstallDelegate Delegate)
```

AST · строки 53–61

```
56 Если (!ChunkDownloader.IsValid())
58   Записывает в ChunkDownloader значение MakeShareable(new FChunkDownloader())
60 Возвращает ChunkDownloader->OnChunkMounted.Add(Delegate)
```

<a id="sym-598228"></a>

## FChunkDownloaderPlatformWrapper::RemoveChunkInstallDelegate

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 63 · function

```
void FChunkDownloaderPlatformWrapper::RemoveChunkInstallDelegate(FDelegateHandle Delegate)
```

AST · строки 63–70

```
65 Если (!ChunkDownloader.IsValid())
67   Завершает вызов без значения
69 Вызывает ChunkDownloader->OnChunkMounted.Remove(Delegate)
```

<a id="sym-598229"></a>

## FChunkDownloaderPlatformWrapper::GetInstallSpeed

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 73 · function

```
EChunkInstallSpeed::Type FChunkDownloaderPlatformWrapper::GetInstallSpeed()
```

AST · строки 73–73

```
73 Возвращает EChunkInstallSpeed::Fast
```

<a id="sym-598230"></a>

## FChunkDownloaderPlatformWrapper::SetInstallSpeed

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 74 · function

```
bool FChunkDownloaderPlatformWrapper::SetInstallSpeed(EChunkInstallSpeed::Type InstallSpeed)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–74

```
74 Возвращает false
```

<a id="sym-598231"></a>

## FChunkDownloaderPlatformWrapper::DebugStartNextChunk

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 75 · function

```
bool FChunkDownloaderPlatformWrapper::DebugStartNextChunk()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-598232"></a>

## FChunkDownloaderPlatformWrapper::GetProgressReportingTypeSupported

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 76 · function

```
bool FChunkDownloaderPlatformWrapper::GetProgressReportingTypeSupported(EChunkProgressReportingType::Type ReportType)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–76

```
76 Возвращает false
```

<a id="sym-598233"></a>

## FChunkDownloaderPlatformWrapper::GetChunkProgress

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 77 · function

```
float FChunkDownloaderPlatformWrapper::GetChunkProgress(uint32 ChunkID,EChunkProgressReportingType::Type ReportType)
```

AST · строки 77–77

```
77 Возвращает 0
```

<a id="sym-598234"></a>

## FChunkDownloaderPlatformWrapper::FChunkDownloaderPlatformWrapper

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 80 · function

```
FChunkDownloaderPlatformWrapper::FChunkDownloaderPlatformWrapper(TSharedPtr<FChunkDownloader> & ChunkDownloaderRef)
```

AST · строки 80–83

```
81 Инициализирует — : ChunkDownloader(ChunkDownloaderRef)
82 Пустое тело функции.
```

<a id="sym-598235"></a>

## FChunkDownloaderPlatformWrapper::~FChunkDownloaderPlatformWrapper

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 84 · function

```
FChunkDownloaderPlatformWrapper::~FChunkDownloaderPlatformWrapper()
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-598236"></a>

## FChunkDownloaderModule::FChunkDownloaderModule

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 98 · function

```
FChunkDownloaderModule::FChunkDownloaderModule()
```

AST · строки 98–101

```
99 Инициализирует — : ChunkInstallWrapper(new FChunkDownloaderPlatformWrapper(ChunkDownloader))
100 Пустое тело функции.
```

<a id="sym-598237"></a>

## FChunkDownloaderModule::GetPlatformChunkInstall

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 103 · function

```
IPlatformChunkInstall * FChunkDownloaderModule::GetPlatformChunkInstall()
```

Возвращает результат ChunkInstallWrapper.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает ChunkInstallWrapper.Get()
```

<a id="sym-598238"></a>

## FChunkDownloaderModule::StartupModule

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 109 · function

```
void FChunkDownloaderModule::StartupModule()
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-598239"></a>

## FChunkDownloaderModule::ShutdownModule

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 113 · function

```
void FChunkDownloaderModule::ShutdownModule()
```

AST · строки 113–119

```
115 Если (ChunkDownloader.IsValid())
117   Вызывает ChunkDownloader->Finalize()
```

<a id="sym-598240"></a>

## FChunkDownloader::Get

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 128 · function

```
TSharedPtr<FChunkDownloader> FChunkDownloader::Get()
```

AST · строки 128–137

```
130 Объявляет — FChunkDownloaderModule* Module = FModuleManager::LoadModulePtr<FChunkDownloaderModule>(ChunkDownloaderModuleName);
131 Если (Module != nullptr)
134   Возвращает Module->ChunkDownloader
136 Возвращает TSharedPtr<FChunkDownloader>()
```

<a id="sym-598241"></a>

## FChunkDownloader::GetChecked

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 140 · function

```
TSharedRef<FChunkDownloader> FChunkDownloader::GetChecked()
```

AST · строки 140–144

```
142 Объявляет — FChunkDownloaderModule& Module = FModuleManager::LoadModuleChecked<FChunkDownloaderModule>(ChunkDownloaderModuleName);
143 Возвращает Module.ChunkDownloader.ToSharedRef()
```

<a id="sym-598242"></a>

## FChunkDownloader::GetOrCreate

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 147 · function

```
TSharedRef<FChunkDownloader> FChunkDownloader::GetOrCreate()
```

AST · строки 147–155

```
149 Объявляет — FChunkDownloaderModule& Module = FModuleManager::LoadModuleChecked<FChunkDownloaderModule>(ChunkDownloaderModuleName);
150 Если (!Module.ChunkDownloader.IsValid())
152   Записывает в Module.ChunkDownloader значение MakeShareable(new FChunkDownloader())
154 Возвращает Module.ChunkDownloader.ToSharedRef()
```

<a id="sym-598243"></a>

## FChunkDownloader::Shutdown

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 158 · function

```
void FChunkDownloader::Shutdown()
```

AST · строки 158–170

```
160 Объявляет — FChunkDownloaderModule* Module = FModuleManager::LoadModulePtr<FChunkDownloaderModule>(ChunkDownloaderModuleName);
161 Если (Module != nullptr)
164   Если (Module->ChunkDownloader.IsValid())
166     Вызывает Module->ChunkDownloader->Finalize()
167     Вызывает Module->ChunkDownloader.Reset()
```

<a id="sym-598244"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ChunkDownloader/Source/Private/ChunkDownloaderModule.cpp, строка 172 · prototype

```
IMPLEMENT_MODULE(FChunkDownloaderModule,ChunkDownloader)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-598245"></a>

## FDownload::FDownload

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 12 · function

```
FDownload::FDownload(const TSharedRef<FChunkDownloader> & DownloaderIn,const TSharedRef<FChunkDownloader::FPakFile> & PakFileIn)
```

AST · строки 12–21

```
13 Инициализирует — : Downloader(DownloaderIn) , PakFile(PakFileIn) , TargetFile(Downloader->CacheFolder / PakFileIn->Entry.FileName)
18 Вызывает check(!PakFile->bIsCached)
19 Вызывает check(!PakFile->bIsEmbedded)
20 Вызывает check(!PakFile->bIsMounted)
```

<a id="sym-598246"></a>

## FDownload::~FDownload

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 23 · function

```
FDownload::~FDownload()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-598247"></a>

## FDownload::Start

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 27 · function

```
void FDownload::Start()
```

AST · строки 27–48

```
29 Вызывает check(!bHasCompleted)
32 Если (!HasDeviceSpaceRequired())
34   Объявляет — TWeakPtr<FDownload> WeakThisPtr = AsShared();
35   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([WeakThisPtr](float Unused) { TSharedPtr<FDownload> SharedThis = WeakThisPtr.Pin(); if (SharedThis.IsValid()) { SharedThis->OnCompleted(false, LOCTEXT("NotEnoughSpace", "Not enough space on device.")); } return false; }), 1.0)
43   Завершает вызов без значения
47 Вызывает StartDownload(0)
```

<a id="sym-598248"></a>

## FDownload::Start::__anon6452d1d30102

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 35 · function

```
FDownload::Start::__anon6452d1d30102(float Unused)
```

Лямбда AST · строки 35–42

```
35 Захват лямбды — [WeakThisPtr]
36 Объявляет — TSharedPtr<FDownload> SharedThis = WeakThisPtr.Pin();
37 Если (SharedThis.IsValid())
39   Вызывает SharedThis->OnCompleted(false, LOCTEXT("NotEnoughSpace", "Not enough space on device."))
41 Возвращает false
```

<a id="sym-598249"></a>

## FDownload::Cancel

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 50 · function

```
void FDownload::Cancel(bool bResult)
```

AST · строки 50–64

```
52 Вызывает check(!bHasCompleted)
53 Вызывает UE_LOGF(LogChunkDownloader, Warning, "Canceling download of '%ls'. result=%ls", *PakFile->Entry.FileName, bResult ? TEXT("true") : TEXT("false"))
56 Если (!bIsCancelled)
58   Записывает в bIsCancelled значение true
59   Вызывает CancelCallback()
63 Вызывает OnCompleted(bResult, FText::Format(LOCTEXT("DownloadCanceled", "Download of '%s' was canceled."), FText::FromString(PakFile->Entry.FileName)))
```

<a id="sym-598250"></a>

## FDownload::UpdateFileSize

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 66 · function

```
void FDownload::UpdateFileSize()
```

AST · строки 66–71

```
68 Объявляет — IFileManager& FileManager = IFileManager::Get();
69 Объявляет — int64 FileSizeOnDisk = FileManager.FileSize(*TargetFile);
70 Записывает в PakFile->SizeOnDisk значение (FileSizeOnDisk > 0) ? (uint64)FileSizeOnDisk : 0
```

<a id="sym-598251"></a>

## FDownload::ValidateFile

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 73 · function

```
bool FDownload::ValidateFile() const
```

AST · строки 73–92

```
75 Если (PakFile->SizeOnDisk != PakFile->Entry.FileSize)
77   Вызывает UE_LOGF(LogChunkDownloader, Error, "Size mismatch. Expected %llu, got %llu", PakFile->Entry.FileSize, PakFile->SizeOnDisk)
78   Возвращает false
81 Если (PakFile->Entry.FileVersion.StartsWith(TEXT("SHA1:")))
84   Если (!FChunkDownloader::CheckFileSha1Hash(TargetFile, PakFile->Entry.FileVersion))
86     Вызывает UE_LOGF(LogChunkDownloader, Error, "Checksum mismatch. Expected %ls", *PakFile->Entry.FileVersion)
87     Возвращает false
91 Возвращает true
```

<a id="sym-598252"></a>

## FDownload::HasDeviceSpaceRequired

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 94 · function

```
bool FDownload::HasDeviceSpaceRequired() const
```

AST · строки 94–110

```
96 Объявляет — uint64 TotalDiskSpace = 0;
97 Объявляет — uint64 TotalDiskFreeSpace = 0;
98 Если (FPlatformMisc::GetDiskTotalAndFreeSpace(Downloader->CacheFolder, TotalDiskSpace, TotalDiskFreeSpace))
100   Объявляет — uint64 BytesNeeded = PakFile->Entry.FileSize - PakFile->SizeOnDisk;
101   Если (TotalDiskFreeSpace < BytesNeeded)
104     Вызывает UE_LOGF(LogChunkDownloader, Warning, "Unable to download '%ls'. Needed %llu bytes had %llu bytes free (of %llu bytes)", *PakFile->Entry.FileName, PakFile->Entry.FileSize, TotalDiskFreeSpace, TotalDiskSpace)
106     Возвращает false
109 Возвращает true
```

<a id="sym-598253"></a>

## FDownload::StartDownload

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 112 · function

```
void FDownload::StartDownload(int TryNumber)
```

AST · строки 112–137

```
115 Вызывает check(!bHasCompleted)
116 Записывает в BeginTime значение FDateTime::UtcNow()
117 Вызывает OnDownloadProgress(0)
120 Вызывает check(Downloader->BuildBaseUrls.Num() > 0)
121 Объявляет — FString Url = Downloader->BuildBaseUrls[TryNumber % Downloader->BuildBaseUrls.Num()] / PakFile->Entry.RelativeUrl;
122 Вызывает UE_LOGF(LogChunkDownloader, Log, "Downloading %ls from %ls", *PakFile->Entry.FileName, *Url)
123 Объявляет — TWeakPtr<FDownload> WeakThisPtr = AsShared();
124 Записывает в CancelCallback значение PlatformStreamDownload(Url, TargetFile, [WeakThisPtr](int32 BytesReceived) { TSharedPtr<FDownload> SharedThis = WeakThisPtr.Pin(); if (SharedThis.IsValid() && !SharedThis->bHasCompleted) { SharedThis->OnDownloadProgress(BytesReceived); } }, [WeakThisPtr, TryNumber, Url](int32 HttpStatus) { TSharedPtr<FDownload> SharedThis = WeakThisPtr.Pin(); if (SharedThis.IsValid() && !SharedThis->bHasCompleted) { SharedThis->OnDownloadComplete(Url, TryNumber, HttpStatus); } })
```

<a id="sym-598254"></a>

## FDownload::StartDownload::__anon6452d1d30202

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 124 · function

```
FDownload::StartDownload::__anon6452d1d30202(int32 BytesReceived)
```

Лямбда AST · строки 124–130

```
124 Захват лямбды — [WeakThisPtr]
125 Объявляет — TSharedPtr<FDownload> SharedThis = WeakThisPtr.Pin();
126 Если (SharedThis.IsValid() && !SharedThis->bHasCompleted)
128   Вызывает SharedThis->OnDownloadProgress(BytesReceived)
```

<a id="sym-598255"></a>

## FDownload::StartDownload::__anon6452d1d30302

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 130 · function

```
FDownload::StartDownload::__anon6452d1d30302(int32 HttpStatus)
```

Лямбда AST · строки 130–136

```
130 Захват лямбды — [WeakThisPtr, TryNumber, Url]
131 Объявляет — TSharedPtr<FDownload> SharedThis = WeakThisPtr.Pin();
132 Если (SharedThis.IsValid() && !SharedThis->bHasCompleted)
134   Вызывает SharedThis->OnDownloadComplete(Url, TryNumber, HttpStatus)
```

<a id="sym-598256"></a>

## FDownload::OnDownloadProgress

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 139 · function

```
void FDownload::OnDownloadProgress(int32 BytesReceived)
```

AST · строки 139–144

```
141 Обновляет Downloader->LoadingModeStats.BytesDownloaded операцией -= с LastBytesReceived
142 Записывает в LastBytesReceived значение BytesReceived
143 Обновляет Downloader->LoadingModeStats.BytesDownloaded операцией += с LastBytesReceived
```

<a id="sym-598257"></a>

## FDownload::OnDownloadComplete

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 146 · function

```
void FDownload::OnDownloadComplete(const FString & Url,int TryNumber,int32 HttpStatus)
```

AST · строки 146–201

```
149 Вызывает check(!bHasCompleted)
152 Вызывает UpdateFileSize()
155 Если (Downloader->OnDownloadAnalytics)
157   Вызывает Downloader->OnDownloadAnalytics(PakFile->Entry.FileName, Url, PakFile->SizeOnDisk, FDateTime::UtcNow() - BeginTime, HttpStatus)
161 Если (EHttpResponseCodes::IsOk(HttpStatus))
164   Если (ValidateFile())
166     Записывает в PakFile->bIsCached значение true
167     Вызывает OnCompleted(true, FText())
168     Завершает вызов без значения
172   Вызывает UE_LOGF(LogChunkDownloader, Error, "%ls from %ls failed validation", *TargetFile, *Url)
173   Вызывает IPlatformFile::GetPlatformPhysical().DeleteFile(*TargetFile)
177 Если (!HasDeviceSpaceRequired())
179   Вызывает OnCompleted(false, LOCTEXT("NotEnoughSpace", "Not enough space on device."))
180   Завершает вызов без значения
184 Объявляет — float SecondsToDelay = (TryNumber + 1) * 5.0f;
185 Если (SecondsToDelay > 60)
187   Записывает в SecondsToDelay значение 60
191 Вызывает UE_LOGF(LogChunkDownloader, Log, "Will re-attempt to download %ls in %f seconds", *PakFile->Entry.FileName, SecondsToDelay)
192 Объявляет — TWeakPtr<FDownload> WeakThisPtr = AsShared();
193 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([WeakThisPtr, TryNumber](float Unused) { TSharedPtr<FDownload> SharedThis = WeakThisPtr.Pin(); if (SharedThis.IsValid() && !SharedThis->bHasCompleted) { SharedThis->StartDownload(TryNumber + 1); } return false; }), SecondsToDelay)
```

<a id="sym-598258"></a>

## FDownload::OnDownloadComplete::__anon6452d1d30402

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 193 · function

```
FDownload::OnDownloadComplete::__anon6452d1d30402(float Unused)
```

Лямбда AST · строки 193–200

```
193 Захват лямбды — [WeakThisPtr, TryNumber]
194 Объявляет — TSharedPtr<FDownload> SharedThis = WeakThisPtr.Pin();
195 Если (SharedThis.IsValid() && !SharedThis->bHasCompleted)
197   Вызывает SharedThis->StartDownload(TryNumber + 1)
199 Возвращает false
```

<a id="sym-598259"></a>

## FDownload::OnCompleted

Plugins/Runtime/ChunkDownloader/Source/Private/Download.cpp, строка 203 · function

```
void FDownload::OnCompleted(bool bSuccess,const FText & ErrorText)
```

AST · строки 203–235

```
206 Вызывает check(!bHasCompleted)
207 Записывает в bHasCompleted значение true
210 Вызывает OnDownloadProgress(bSuccess ? PakFile->SizeOnDisk : 0)
211 Операция — ++Downloader->LoadingModeStats.FilesDownloaded
212 Если (!bSuccess && !ErrorText.IsEmpty())
214   Записывает в Downloader->LoadingModeStats.LastError значение ErrorText
218 Перебор — for (const auto& Callback : PakFile->PostDownloadCallbacks)
220   Вызывает Downloader->ExecuteNextTick(Callback, bSuccess)
222 Вызывает PakFile->PostDownloadCallbacks.Empty()
225 Если (ensure(Downloader->DownloadRequests.RemoveSingle(PakFile) > 0))
227   Вызывает Downloader->IssueDownloads()
231 Если (PakFile->Download.Get() == this)
233   Вызывает PakFile->Download.Reset()
```

<a id="sym-598260"></a>

## FDownload::FDownload

Plugins/Runtime/ChunkDownloader/Source/Private/Download.h, строка 11 · prototype

```
FDownload::FDownload(const TSharedRef<FChunkDownloader> & DownloaderIn,const TSharedRef<FChunkDownloader::FPakFile> & PakFileIn)
```

[Разбор связанной реализации](symbols-0599.md#sym-598245)

<a id="sym-598261"></a>

## FDownload::~FDownload

Plugins/Runtime/ChunkDownloader/Source/Private/Download.h, строка 12 · prototype

```
FDownload::~FDownload()
```

[Разбор связанной реализации](symbols-0599.md#sym-598246)

<a id="sym-598262"></a>

## FDownload::HasCompleted

Plugins/Runtime/ChunkDownloader/Source/Private/Download.h, строка 14 · function

```
bool FDownload::HasCompleted() const
```

AST · строки 14–14

```
14 Возвращает bHasCompleted
```

<a id="sym-598263"></a>

## FDownload::GetProgress

Plugins/Runtime/ChunkDownloader/Source/Private/Download.h, строка 15 · function

```
int32 FDownload::GetProgress() const
```

AST · строки 15–15

```
15 Возвращает LastBytesReceived
```

<a id="sym-598264"></a>

## FDownload::Start

Plugins/Runtime/ChunkDownloader/Source/Private/Download.h, строка 17 · prototype

```
void FDownload::Start()
```

[Разбор связанной реализации](symbols-0599.md#sym-598247)

<a id="sym-598265"></a>

## FDownload::Cancel

Plugins/Runtime/ChunkDownloader/Source/Private/Download.h, строка 18 · prototype

```
void FDownload::Cancel(bool bResult)
```

[Разбор связанной реализации](symbols-0599.md#sym-598249)

<a id="sym-598266"></a>

## FDownload::UpdateFileSize

Plugins/Runtime/ChunkDownloader/Source/Private/Download.h, строка 26 · prototype

```
void FDownload::UpdateFileSize()
```

[Разбор связанной реализации](symbols-0599.md#sym-598250)

<a id="sym-598267"></a>

## FDownload::ValidateFile

Plugins/Runtime/ChunkDownloader/Source/Private/Download.h, строка 27 · prototype

```
bool FDownload::ValidateFile() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598251)

<a id="sym-598268"></a>

## FDownload::HasDeviceSpaceRequired

Plugins/Runtime/ChunkDownloader/Source/Private/Download.h, строка 28 · prototype

```
bool FDownload::HasDeviceSpaceRequired() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598252)

<a id="sym-598269"></a>

## FDownload::StartDownload

Plugins/Runtime/ChunkDownloader/Source/Private/Download.h, строка 29 · prototype

```
void FDownload::StartDownload(int TryNumber)
```

[Разбор связанной реализации](symbols-0599.md#sym-598253)

<a id="sym-598270"></a>

## FDownload::OnDownloadProgress

Plugins/Runtime/ChunkDownloader/Source/Private/Download.h, строка 30 · prototype

```
void FDownload::OnDownloadProgress(int32 BytesReceived)
```

[Разбор связанной реализации](symbols-0599.md#sym-598256)

<a id="sym-598271"></a>

## FDownload::OnDownloadComplete

Plugins/Runtime/ChunkDownloader/Source/Private/Download.h, строка 31 · prototype

```
void FDownload::OnDownloadComplete(const FString & Url,int TryNumber,int32 HttpStatus)
```

[Разбор связанной реализации](symbols-0599.md#sym-598257)

<a id="sym-598272"></a>

## FDownload::OnCompleted

Plugins/Runtime/ChunkDownloader/Source/Private/Download.h, строка 32 · prototype

```
void FDownload::OnCompleted(bool bSuccess,const FText & ErrorText)
```

[Разбор связанной реализации](symbols-0599.md#sym-598259)

<a id="sym-598273"></a>

## PlatformStreamDownload

Plugins/Runtime/ChunkDownloader/Source/Private/PlatformStreamDownload.cpp, строка 18 · function

```
FDownloadCancel PlatformStreamDownload(const FString & Url,const FString & TargetFile,const FDownloadProgress & Progress,const FDownloadComplete & Callback)
```

AST · строки 18–24

```
21 Вызывает Callback(0)
23 Возвращает []() {}
```

<a id="sym-598274"></a>

## PlatformStreamDownload::__anond5d3be240102

Plugins/Runtime/ChunkDownloader/Source/Private/PlatformStreamDownload.cpp, строка 23 · function

```
PlatformStreamDownload::__anond5d3be240102()
```

Лямбда AST · строки 23–23

```
23 Захват лямбды — []
23 Пустое тело функции.
```

<a id="sym-598275"></a>

## PlatformStreamDownload

Plugins/Runtime/ChunkDownloader/Source/Private/PlatformStreamDownload.cpp, строка 32 · function

```
FDownloadCancel PlatformStreamDownload(const FString & Url,const FString & TargetFile,const FDownloadProgress & Progress,const FDownloadComplete & Callback)
```

AST · строки 32–38

```
35 Вызывает Callback(0)
37 Возвращает []() {}
```

<a id="sym-598276"></a>

## PlatformStreamDownload::__anond5d3be240202

Plugins/Runtime/ChunkDownloader/Source/Private/PlatformStreamDownload.cpp, строка 37 · function

```
PlatformStreamDownload::__anond5d3be240202()
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — []
37 Пустое тело функции.
```

<a id="sym-598277"></a>

## PlatformStreamDownload

Plugins/Runtime/ChunkDownloader/Source/Private/PlatformStreamDownload.cpp, строка 45 · function

```
FDownloadCancel PlatformStreamDownload(const FString & Url,const FString & TargetFile,const FDownloadProgress & Progress,const FDownloadComplete & Callback)
```

AST · строки 45–152

```
48 Объявляет — IFileManager& FileManager = IFileManager::Get();
49 Объявляет — int64 FileSizeOnDisk = FileManager.FileSize(*TargetFile);
50 Объявляет — uint64 SizeOnDisk = (FileSizeOnDisk > 0) ? (uint64)FileSizeOnDisk : 0;
53 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
54 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> Request = HttpModule.Get().CreateRequest();
55 Вызывает Request->SetURL(Url)
56 Вызывает Request->SetVerb(TEXT("GET"))
57 Если (SizeOnDisk > 0)
60   Вызывает Request->SetHeader(TEXT("Range"), FString::Printf(TEXT("bytes=%llu-"), SizeOnDisk))
64 Если (Progress)
66   Вызывает Request->OnRequestProgress64().BindLambda([Progress](FHttpRequestPtr HttpRequest, uint64 BytesSent, uint64 BytesReceived) { Progress(BytesReceived); })
72 Вызывает Request->OnProcessRequestComplete().BindLambda([Callback, TargetFile, SizeOnDisk](FHttpRequestPtr HttpRequest, FHttpResponsePtr HttpResponse, bool bSuccess) { // check response int32 HttpStatus = 0; if (HttpResponse.IsValid()) { HttpStatus = HttpResponse->GetResponseCode(); bool bHeadersOk = EHttpResponseCodes::IsOk(HttpStatus); const bool bIsPartialContent = (HttpStatus == 206); if (bIsPartialContent) { static const FString ContentRangeHeader = TEXT("Content-Range"); // if we got partial content, make sure the Content-Range header is what we expect FString ExpectedHeaderPrefix = FString::Printf(TEXT("bytes %llu-"), SizeOnDisk); FString HeaderValue = HttpResponse->GetHeader(ContentRangeHeader); if (!HeaderValue.StartsWith(ExpectedHeaderPrefix)) { UE_LOGF(LogChunkDownloader, Error, "Content-Range for %ls was '%ls' but expected '%ls' prefix", *HttpRequest->GetURL(), *HeaderValue, *ExpectedHeaderPrefix); bHeadersOk = false; } } // see if the headers are alright if (bHeadersOk) { // open the file for writing IFileHandle* ManifestFile = IPlatformFile::GetPlatformPhysical().OpenWrite(*TargetFile, SizeOnDisk > 0 && bIsPartialContent); if (ManifestFile != nullptr) { // write to the file const TArray<uint8>& Content = HttpResponse->GetContent(); bSuccess = ManifestFile->Write(&Content[0], Content.Num()); // close the file delete ManifestFile; // handle failure if (!bSuccess) { UE_LOGF(LogChunkDownloader, Error, "Write error writing to %ls", *TargetFile); // delete the file (space issue?) IPlatformFile::GetPlatformPhysical().DeleteFile(*TargetFile); } } else { UE_LOGF(LogChunkDownloader, Error, "Unable to save file to %ls", *TargetFile); // delete the file (space issue?) if (SizeOnDisk > 0) { IPlatformFile::GetPlatformPhysical().DeleteFile(*TargetFile); } } } else { UE_LOGF(LogChunkDownloader, Error, "HTTP %d returned from '%ls'", HttpStatus, *HttpRequest->GetURL()); // if the server responded with anything not ok (and not a server error), then delete the file for next time if (HttpStatus < 500 && SizeOnDisk > 0) { IPlatformFile::GetPlatformPhysical().DeleteFile(*TargetFile); } } } else { UE_LOGF(LogChunkDownloader, Error, "HTTP connection issue downloading '%ls'", *HttpRequest->GetURL()); } // invoke the callback if (Callback) { Callback(HttpStatus); } })
148 Вызывает Request->ProcessRequest()
149 Возвращает [Request]() { Request->CancelRequest(); }
```

<a id="sym-598278"></a>

## PlatformStreamDownload::__anond5d3be240302

Plugins/Runtime/ChunkDownloader/Source/Private/PlatformStreamDownload.cpp, строка 66 · function

```
PlatformStreamDownload::__anond5d3be240302(FHttpRequestPtr HttpRequest, uint64 BytesSent, uint64 BytesReceived)
```

Лямбда AST · строки 66–68

```
66 Захват лямбды — [Progress]
67 Вызывает Progress(BytesReceived)
```

<a id="sym-598279"></a>

## PlatformStreamDownload::__anond5d3be240402

Plugins/Runtime/ChunkDownloader/Source/Private/PlatformStreamDownload.cpp, строка 72 · function

```
PlatformStreamDownload::__anond5d3be240402(FHttpRequestPtr HttpRequest, FHttpResponsePtr HttpResponse, bool bSuccess)
```

Лямбда AST · строки 72–147

```
72 Захват лямбды — [Callback, TargetFile, SizeOnDisk]
74 Объявляет — int32 HttpStatus = 0;
75 Если (HttpResponse.IsValid())
77   Записывает в HttpStatus значение HttpResponse->GetResponseCode()
78   Объявляет — bool bHeadersOk = EHttpResponseCodes::IsOk(HttpStatus);
79   Объявляет — const bool bIsPartialContent = (HttpStatus == 206);
80   Если (bIsPartialContent)
82     Объявляет — static const FString ContentRangeHeader = TEXT("Content-Range");
84     Объявляет — FString ExpectedHeaderPrefix = FString::Printf(TEXT("bytes %llu-"), SizeOnDisk);
85     Объявляет — FString HeaderValue = HttpResponse->GetHeader(ContentRangeHeader);
86     Если (!HeaderValue.StartsWith(ExpectedHeaderPrefix))
88       Вызывает UE_LOGF(LogChunkDownloader, Error, "Content-Range for %ls was '%ls' but expected '%ls' prefix", *HttpRequest->GetURL(), *HeaderValue, *ExpectedHeaderPrefix)
89       Записывает в bHeadersOk значение false
94   Если (bHeadersOk)
97     Объявляет — IFileHandle* ManifestFile = IPlatformFile::GetPlatformPhysical().OpenWrite(*TargetFile, SizeOnDisk > 0 && bIsPartialContent);
98     Если (ManifestFile != nullptr)
101       Объявляет — const TArray<uint8>& Content = HttpResponse->GetContent();
102       Записывает в bSuccess значение ManifestFile->Write(&Content[0], Content.Num())
104       Операция — delete ManifestFile
107       Если (!bSuccess)
109         Вызывает UE_LOGF(LogChunkDownloader, Error, "Write error writing to %ls", *TargetFile)
112         Вызывает IPlatformFile::GetPlatformPhysical().DeleteFile(*TargetFile)
115     Иначе
117       Вызывает UE_LOGF(LogChunkDownloader, Error, "Unable to save file to %ls", *TargetFile)
120       Если (SizeOnDisk > 0)
122         Вызывает IPlatformFile::GetPlatformPhysical().DeleteFile(*TargetFile)
126   Иначе
128     Вызывает UE_LOGF(LogChunkDownloader, Error, "HTTP %d returned from '%ls'", HttpStatus, *HttpRequest->GetURL())
131     Если (HttpStatus < 500 && SizeOnDisk > 0)
133       Вызывает IPlatformFile::GetPlatformPhysical().DeleteFile(*TargetFile)
137 Иначе
139   Вызывает UE_LOGF(LogChunkDownloader, Error, "HTTP connection issue downloading '%ls'", *HttpRequest->GetURL())
143 Если (Callback)
145   Вызывает Callback(HttpStatus)
```

<a id="sym-598280"></a>

## PlatformStreamDownload::__anond5d3be240502

Plugins/Runtime/ChunkDownloader/Source/Private/PlatformStreamDownload.cpp, строка 149 · function

```
PlatformStreamDownload::__anond5d3be240502()
```

Лямбда AST · строки 149–151

```
149 Захват лямбды — [Request]
150 Вызывает Request->CancelRequest()
```

<a id="sym-598281"></a>

## PlatformStreamDownload

Plugins/Runtime/ChunkDownloader/Source/Private/PlatformStreamDownload.h, строка 14 · prototype

```
FDownloadCancel PlatformStreamDownload(const FString & Url,const FString & TargetFile,const FDownloadProgress & Progress,const FDownloadComplete & Callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-598282"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 35 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FPlatformChunkInstallMultiDelegate,uint32,bool)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlatformChunkInstallMultiDelegate,uint32,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-598283"></a>

## FChunkDownloader::~FChunkDownloader

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 40 · prototype

```
UE_API FChunkDownloader::~FChunkDownloader()
```

[Разбор связанной реализации](symbols-0599.md#sym-598183)

<a id="sym-598284"></a>

## FChunkDownloader::Get

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 44 · prototype

```
UE_API TSharedPtr<FChunkDownloader> FChunkDownloader::Get()
```

[Разбор связанной реализации](symbols-0599.md#sym-598240)

Комментарий исходника

```
static getters
```

<a id="sym-598285"></a>

## FChunkDownloader::GetChecked

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 45 · prototype

```
UE_API TSharedRef<FChunkDownloader> FChunkDownloader::GetChecked()
```

[Разбор связанной реализации](symbols-0599.md#sym-598241)

<a id="sym-598286"></a>

## FChunkDownloader::GetOrCreate

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 46 · prototype

```
UE_API TSharedRef<FChunkDownloader> FChunkDownloader::GetOrCreate()
```

[Разбор связанной реализации](symbols-0599.md#sym-598242)

<a id="sym-598287"></a>

## FChunkDownloader::Shutdown

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 47 · prototype

```
UE_API void FChunkDownloader::Shutdown()
```

[Разбор связанной реализации](symbols-0599.md#sym-598243)

<a id="sym-598288"></a>

## FChunkDownloader::Initialize

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 50 · prototype

```
UE_API void FChunkDownloader::Initialize(const FString & PlatformName,int32 TargetDownloadsInFlight)
```

[Разбор связанной реализации](symbols-0599.md#sym-598185)

Комментарий исходника

```
initialize the download manager (populates the list of cached pak files from disk). Call only once.
```

<a id="sym-598289"></a>

## FChunkDownloader::Finalize

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 54 · prototype

```
UE_API void FChunkDownloader::Finalize()
```

[Разбор связанной реализации](symbols-0599.md#sym-598189)

Комментарий исходника

```
unmount all chunks and cancel any downloads in progress (preserving partial downloads).
Call only once, don't reuse this object, make a new one.
```

<a id="sym-598290"></a>

## FChunkDownloader::LoadCachedBuild

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 57 · prototype

```
UE_API bool FChunkDownloader::LoadCachedBuild(const FString & DeploymentName)
```

[Разбор связанной реализации](symbols-0599.md#sym-598186)

Комментарий исходника

```
try to load a cached build ID from disk (good to do before updating build so it can possibly no-op)
```

<a id="sym-598291"></a>

## FChunkDownloader::UpdateBuild

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 64 · prototype

```
UE_API void FChunkDownloader::UpdateBuild(const FString & DeploymentName,const FString & ContentBuildId,const FCallback & Callback)
```

[Разбор связанной реализации](symbols-0599.md#sym-598188)

Комментарий исходника

```
set the the content build id
if the content build id has changed, we pull the new BuildManifest from CDN and load it.
the client should compare ContentBuildId with its current embedded build id to determine if this content is
even compatible BEFORE calling this function. e.g. ContentBuildId="v1.4.22-r23928293" we might consider BUILD_VERSION="1.4.1"
compatible but BUILD_VERSION="1.3.223" incompatible (needing an update)
```

<a id="sym-598292"></a>

## FChunkDownloader::GetContentBuildId

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 67 · function

```
const FString & FChunkDownloader::GetContentBuildId() const
```

Границы Ctags · строки 67–67

```
67 Возвращает ContentBuildId
```

<a id="sym-598293"></a>

## FChunkDownloader::GetDeploymentName

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 69 · function

```
const FString & FChunkDownloader::GetDeploymentName() const
```

Границы Ctags · строки 69–69

```
69 Возвращает LastDeploymentName
```

<a id="sym-598294"></a>

## FChunkDownloader::DumpLoadedChunks

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 81 · prototype

```
UE_API void FChunkDownloader::DumpLoadedChunks()
```

[Разбор связанной реализации](symbols-0599.md#sym-598196)

<a id="sym-598295"></a>

## FChunkDownloader::ChunkStatusToString

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 84 · prototype

```
UE_API const TCHAR * FChunkDownloader::ChunkStatusToString(EChunkStatus Status)
```

[Разбор связанной реализации](symbols-0599.md#sym-598197)

Комментарий исходника

```
chunk status as logable string
```

<a id="sym-598296"></a>

## FChunkDownloader::GetChunkStatus

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 87 · prototype

```
UE_API EChunkStatus FChunkDownloader::GetChunkStatus(int32 ChunkId) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598194)

Комментарий исходника

```
get the current status of the specified chunk
```

<a id="sym-598297"></a>

## FChunkDownloader::GetAllChunkIds

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 90 · prototype

```
UE_API void FChunkDownloader::GetAllChunkIds(TArray<int32> & OutChunkIds) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598195)

Комментарий исходника

```
return a list of all chunk IDs in the current manifest
```

<a id="sym-598298"></a>

## FChunkDownloader::MountChunks

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 93 · prototype

```
UE_API void FChunkDownloader::MountChunks(const TArray<int32> & ChunkIds,const FCallback & Callback)
```

[Разбор связанной реализации](symbols-0599.md#sym-598222)

Комментарий исходника

```
Download and mount all chunks then fire the callback (convenience wrapper managing multiple MountChunk calls)
```

<a id="sym-598299"></a>

## FChunkDownloader::MountChunk

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 96 · prototype

```
UE_API void FChunkDownloader::MountChunk(int32 ChunkId,const FCallback & Callback)
```

[Разбор связанной реализации](symbols-0599.md#sym-598221)

Комментарий исходника

```
download all pak files, then asynchronously mount them in order (in order among themselves, async with game thread).
```

<a id="sym-598300"></a>

## FChunkDownloader::DownloadChunks

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 99 · prototype

```
UE_API void FChunkDownloader::DownloadChunks(const TArray<int32> & ChunkIds,const FCallback & Callback,int32 Priority=0)
```

[Разбор связанной реализации](symbols-0599.md#sym-598220)

Комментарий исходника

```
Download (Cache) all pak files in these chunks then fire the callback (convenience wrapper managing multiple DownloadChunk calls)
```

<a id="sym-598301"></a>

## FChunkDownloader::DownloadChunk

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 103 · prototype

```
UE_API void FChunkDownloader::DownloadChunk(int32 ChunkId,const FCallback & Callback,int32 Priority=0)
```

[Разбор связанной реализации](symbols-0599.md#sym-598219)

Комментарий исходника

```
download all pak files in the chunk, but don't mount. Callback is fired when all paks have finished caching
(whether success or failure). Downloads will retry forever, but might fail due to space issues.
```

<a id="sym-598302"></a>

## FChunkDownloader::FlushCache

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 107 · prototype

```
UE_API int FChunkDownloader::FlushCache()
```

[Разбор связанной реализации](symbols-0599.md#sym-598198)

Комментарий исходника

```
flush any cached files (on disk) that are not currently being downloaded to or mounting (does not unmount the corresponding pak files).
this will include full and partial downloads, but not active downloads.
```

<a id="sym-598303"></a>

## FChunkDownloader::ValidateCache

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 112 · prototype

```
UE_API int FChunkDownloader::ValidateCache()
```

[Разбор связанной реализации](symbols-0599.md#sym-598199)

Комментарий исходника

```
validate all fully cached files (blocking) by attempting to read them and check their Version hash.
this automatically deletes any files that don't match. Returns the number of files deleted.
in this case best to return to a simple update map and reinitialize ChunkDownloader (or restart).
```

<a id="sym-598304"></a>

## FChunkDownloader::BeginLoadingMode

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 116 · prototype

```
UE_API void FChunkDownloader::BeginLoadingMode(const FCallback & Callback)
```

[Разбор связанной реализации](symbols-0599.md#sym-598200)

Комментарий исходника

```
Snapshot stats and enter into loading screen mode (pauses all background downloads). Fires callback when all non-background
downloads have completed. If no downloads/mounts are currently queued by the end of the frame, callback will fire next frame.
```

<a id="sym-598305"></a>

## FChunkDownloader::GetLoadingStats

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 138 · function

```
const FStats & FChunkDownloader::GetLoadingStats() const
```

Границы Ctags · строки 138–138

```
138 Возвращает LoadingModeStats
```

<a id="sym-598306"></a>

## FChunkDownloader::GetNumDownloadRequests

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 147 · function

```
int32 FChunkDownloader::GetNumDownloadRequests() const
```

Возвращает результат DownloadRequests.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает DownloadRequests.Num()
```

<a id="sym-598307"></a>

## FChunkDownloader::FChunkDownloader

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 153 · prototype

```
UE_API FChunkDownloader::FChunkDownloader()
```

[Разбор связанной реализации](symbols-0599.md#sym-598182)

<a id="sym-598308"></a>

## FChunkDownloader::CheckFileSha1Hash

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 155 · prototype

```
UE_API bool FChunkDownloader::CheckFileSha1Hash(const FString & FullPathOnDisk,const FString & Sha1HashStr)
```

[Разбор связанной реализации](symbols-0599.md#sym-598172)

<a id="sym-598309"></a>

## FChunkDownloader::SetContentBuildId

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 161 · prototype

```
UE_API void FChunkDownloader::SetContentBuildId(const FString & DeploymentName,const FString & NewContentBuildId)
```

[Разбор связанной реализации](symbols-0599.md#sym-598187)

<a id="sym-598310"></a>

## FChunkDownloader::LoadManifest

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 163 · prototype

```
UE_API void FChunkDownloader::LoadManifest(const TArray<FPakFileEntry> & PakFiles)
```

[Разбор связанной реализации](symbols-0599.md#sym-598210)

<a id="sym-598311"></a>

## FChunkDownloader::TryLoadBuildManifest

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 164 · prototype

```
UE_API void FChunkDownloader::TryLoadBuildManifest(int TryNumber)
```

[Разбор связанной реализации](symbols-0599.md#sym-598206)

<a id="sym-598312"></a>

## FChunkDownloader::TryDownloadBuildManifest

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 165 · prototype

```
UE_API void FChunkDownloader::TryDownloadBuildManifest(int TryNumber)
```

[Разбор связанной реализации](symbols-0599.md#sym-598208)

<a id="sym-598313"></a>

## FChunkDownloader::WaitForMounts

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 167 · prototype

```
UE_API void FChunkDownloader::WaitForMounts()
```

[Разбор связанной реализации](symbols-0599.md#sym-598191)

<a id="sym-598314"></a>

## FChunkDownloader::SaveLocalManifest

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 168 · prototype

```
UE_API void FChunkDownloader::SaveLocalManifest(bool bForce)
```

[Разбор связанной реализации](symbols-0599.md#sym-598190)

<a id="sym-598315"></a>

## FChunkDownloader::UpdateLoadingMode

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 170 · prototype

```
UE_API bool FChunkDownloader::UpdateLoadingMode()
```

[Разбор связанной реализации](symbols-0599.md#sym-598202)

<a id="sym-598316"></a>

## FChunkDownloader::ComputeLoadingStats

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 171 · prototype

```
UE_API void FChunkDownloader::ComputeLoadingStats()
```

[Разбор связанной реализации](symbols-0599.md#sym-598203)

<a id="sym-598317"></a>

## FChunkDownloader::UnmountPakFile

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 173 · prototype

```
UE_API void FChunkDownloader::UnmountPakFile(const TSharedRef<FPakFile> & PakFile)
```

[Разбор связанной реализации](symbols-0599.md#sym-598193)

<a id="sym-598318"></a>

## FChunkDownloader::CancelDownload

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 174 · prototype

```
UE_API void FChunkDownloader::CancelDownload(const TSharedRef<FPakFile> & PakFile,bool bResult)
```

[Разбор связанной реализации](symbols-0599.md#sym-598192)

<a id="sym-598319"></a>

## FChunkDownloader::DownloadPakFileInternal

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 175 · prototype

```
UE_API void FChunkDownloader::DownloadPakFileInternal(const TSharedRef<FPakFile> & PakFile,const FCallback & Callback,int32 Priority)
```

[Разбор связанной реализации](symbols-0599.md#sym-598214)

<a id="sym-598320"></a>

## FChunkDownloader::MountChunkInternal

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 177 · prototype

```
UE_API void FChunkDownloader::MountChunkInternal(FChunk & Chunk,const FCallback & Callback)
```

[Разбор связанной реализации](symbols-0599.md#sym-598212)

<a id="sym-598321"></a>

## FChunkDownloader::DownloadChunkInternal

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 178 · prototype

```
UE_API void FChunkDownloader::DownloadChunkInternal(const FChunk & Chunk,const FCallback & Callback,int32 Priority)
```

[Разбор связанной реализации](symbols-0599.md#sym-598211)

<a id="sym-598322"></a>

## FChunkDownloader::CompleteMountTask

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 179 · prototype

```
UE_API void FChunkDownloader::CompleteMountTask(FChunk & Chunk)
```

[Разбор связанной реализации](symbols-0599.md#sym-598217)

<a id="sym-598323"></a>

## FChunkDownloader::UpdateMountTasks

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 181 · prototype

```
UE_API bool FChunkDownloader::UpdateMountTasks(float dts)
```

[Разбор связанной реализации](symbols-0599.md#sym-598218)

<a id="sym-598324"></a>

## FChunkDownloader::ExecuteNextTick

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 182 · prototype

```
UE_API void FChunkDownloader::ExecuteNextTick(const FCallback & Callback,bool bSuccess)
```

[Разбор связанной реализации](symbols-0599.md#sym-598204)

<a id="sym-598325"></a>

## FChunkDownloader::IssueDownloads

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 184 · prototype

```
UE_API void FChunkDownloader::IssueDownloads()
```

[Разбор связанной реализации](symbols-0599.md#sym-598216)

<a id="sym-598326"></a>

## FChunkDownloader::FChunk::IsCached

Plugins/Runtime/ChunkDownloader/Source/Public/ChunkDownloader.h, строка 217 · function

```
bool FChunkDownloader::FChunk::IsCached() const
```

AST · строки 217–227

```
219 Перебор — for (const auto& PakFile : PakFiles)
221   Если (!PakFile->bIsCached)
223     Возвращает false
226 Возвращает true
```

<a id="sym-598327"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputActionDomain.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogUIActionDomain)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-598328"></a>

## UCommonInputActionDomain::ShouldBreakInnerEventFlow

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputActionDomain.cpp, строка 9 · function

```
bool UCommonInputActionDomain::ShouldBreakInnerEventFlow(bool bInputEventHandled) const
```

AST · строки 9–28

```
11 Выбор ветви — switch (InnerBehavior)
13   Ветка ECommonInputEventFlowBehavior::BlockIfActive
15     Возвращает true
17   Ветка ECommonInputEventFlowBehavior::BlockIfHandled
19     Возвращает bInputEventHandled
21   Ветка ECommonInputEventFlowBehavior::NeverBlock
23     Возвращает false
27 Возвращает false
```

<a id="sym-598329"></a>

## UCommonInputActionDomain::ShouldBreakEventFlow

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputActionDomain.cpp, строка 30 · function

```
bool UCommonInputActionDomain::ShouldBreakEventFlow(bool bDomainHadActiveRoots,bool bInputEventHandledAtLeastOnce) const
```

AST · строки 30–49

```
32 Выбор ветви — switch (Behavior)
34   Ветка ECommonInputEventFlowBehavior::BlockIfActive
36     Возвращает bDomainHadActiveRoots
38   Ветка ECommonInputEventFlowBehavior::BlockIfHandled
40     Возвращает bInputEventHandledAtLeastOnce
42   Ветка ECommonInputEventFlowBehavior::NeverBlock
44     Возвращает false
48 Возвращает false
```

<a id="sym-598330"></a>

## FCommonInputKeyBrushConfiguration::FCommonInputKeyBrushConfiguration

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 18 · function

```
FCommonInputKeyBrushConfiguration::FCommonInputKeyBrushConfiguration()
```

Выполняет присваивание KeyBrush.DrawAs из ESlateBrushDrawType::Image. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в KeyBrush.DrawAs значение ESlateBrushDrawType::Image
```

<a id="sym-598331"></a>

## FCommonInputKeySetBrushConfiguration::FCommonInputKeySetBrushConfiguration

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 23 · function

```
FCommonInputKeySetBrushConfiguration::FCommonInputKeySetBrushConfiguration()
```

Выполняет присваивание KeyBrush.DrawAs из ESlateBrushDrawType::Image. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в KeyBrush.DrawAs значение ESlateBrushDrawType::Image
```

<a id="sym-598332"></a>

## CommonUIUtils::TryGetInputBrushFromDataMap

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 30 · function

```
bool CommonUIUtils::TryGetInputBrushFromDataMap(FSlateBrush & OutBrush,const FKey & InKey,const TArray<FCommonInputKeyBrushConfiguration> & InInputBrushDataMap)
```

AST · строки 30–44

```
32 Объявляет — const FCommonInputKeyBrushConfiguration* DisplayConfig = InInputBrushDataMap.FindByPredicate([&InKey](const FCommonInputKeyBrushConfiguration& KeyBrushPair) -> bool { return KeyBrushPair.Key.IsSameResolvedKey(InKey); });
37 Если (DisplayConfig)
39   Записывает в OutBrush значение DisplayConfig->GetInputBrush()
40   Возвращает true
43 Возвращает false
```

<a id="sym-598333"></a>

## CommonUIUtils::TryGetInputBrushFromDataMap::__anon9e2ce58b0102

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 33 · function

```
bool CommonUIUtils::TryGetInputBrushFromDataMap::__anon9e2ce58b0102(const FCommonInputKeyBrushConfiguration& KeyBrushPair)
```

Лямбда AST · строки 33–35

```
32 Захват лямбды — [&InKey]
34 Возвращает KeyBrushPair.Key.IsSameResolvedKey(InKey)
```

<a id="sym-598334"></a>

## CommonUIUtils::TryGetInputBrushFromKeySets

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 46 · function

```
bool CommonUIUtils::TryGetInputBrushFromKeySets(FSlateBrush & OutBrush,const TArray<FKey> & InKeys,const TArray<FCommonInputKeySetBrushConfiguration> & InInputBrushKeySets)
```

AST · строки 46–83

```
49 Объявляет — const FCommonInputKeySetBrushConfiguration* DisplayConfig = InInputBrushKeySets.FindByPredicate([&InKeys](const FCommonInputKeySetBrushConfiguration& KeyBrushPair) -> bool { if (KeyBrushPair.Keys.Num() < 2) { return false; } if (InKeys.Num() == KeyBrushPair.Keys.Num()) { for (const FKey& Key : InKeys) { const bool bContainsKey = KeyBrushPair.Keys.ContainsByPredicate([Key](const FKey& BrushKey) { return BrushKey.IsSameResolvedKey(Key); }); if (!bContainsKey) { return false; } } return true; } return false; });
76 Если (DisplayConfig)
78   Записывает в OutBrush значение DisplayConfig->GetInputBrush()
79   Возвращает true
82 Возвращает false
```

<a id="sym-598335"></a>

## CommonUIUtils::TryGetInputBrushFromKeySets::__anon9e2ce58b0202

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 50 · function

```
bool CommonUIUtils::TryGetInputBrushFromKeySets::__anon9e2ce58b0202(const FCommonInputKeySetBrushConfiguration& KeyBrushPair)
```

Лямбда AST · строки 50–74

```
49 Захват лямбды — [&InKeys]
51 Если (KeyBrushPair.Keys.Num() < 2)
53   Возвращает false
56 Если (InKeys.Num() == KeyBrushPair.Keys.Num())
58   Перебор — for (const FKey& Key : InKeys)
60     Объявляет — const bool bContainsKey = KeyBrushPair.Keys.ContainsByPredicate([Key](const FKey& BrushKey) { return BrushKey.IsSameResolvedKey(Key); });
64     Если (!bContainsKey)
66       Возвращает false
70   Возвращает true
73 Возвращает false
```

<a id="sym-598336"></a>

## CommonUIUtils::TryGetInputBrushFromKeySets::__anon9e2ce58b0202::__anon9e2ce58b0302

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 61 · function

```
CommonUIUtils::TryGetInputBrushFromKeySets::__anon9e2ce58b0202::__anon9e2ce58b0302(const FKey& BrushKey)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [Key]
62 Возвращает BrushKey.IsSameResolvedKey(Key)
```

<a id="sym-598337"></a>

## UCommonUIInputData::NeedsLoadForServer

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 86 · function

```
bool UCommonUIInputData::NeedsLoadForServer() const
```

AST · строки 86–90

```
88 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>();
89 Возвращает UISettings->bLoadWidgetsOnDedicatedServer
```

<a id="sym-598338"></a>

## UCommonInputBaseControllerData::NeedsLoadForServer

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 92 · function

```
bool UCommonInputBaseControllerData::NeedsLoadForServer() const
```

AST · строки 92–96

```
94 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>();
95 Возвращает UISettings->bLoadWidgetsOnDedicatedServer
```

<a id="sym-598339"></a>

## UCommonInputBaseControllerData::TryGetInputBrush

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 98 · function

```
bool UCommonInputBaseControllerData::TryGetInputBrush(FSlateBrush & OutBrush,const FKey & Key) const
```

Возвращает результат CommonUIUtils::TryGetInputBrushFromDataMap с аргументами OutBrush, Key, InputBrushDataMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает CommonUIUtils::TryGetInputBrushFromDataMap(OutBrush, Key, InputBrushDataMap)
```

<a id="sym-598340"></a>

## UCommonInputBaseControllerData::TryGetInputBrush

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 103 · function

```
bool UCommonInputBaseControllerData::TryGetInputBrush(FSlateBrush & OutBrush,const TArray<FKey> & Keys) const
```

AST · строки 103–116

```
105 Если (Keys.Num() == 0)
107   Возвращает false
110 Если (Keys.Num() == 1)
112   Возвращает CommonUIUtils::TryGetInputBrushFromDataMap(OutBrush, Keys[0], InputBrushDataMap)
115 Возвращает CommonUIUtils::TryGetInputBrushFromKeySets(OutBrush, Keys, InputBrushKeySets)
```

<a id="sym-598341"></a>

## UCommonInputBaseControllerData::PreSave

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 118 · function

```
void UCommonInputBaseControllerData::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 118–138

```
120 Вызывает Super::PreSave(ObjectSaveContext)
122 Если (!ObjectSaveContext.IsProceduralSave())
125   Объявляет — TArray<FKey> AllKeys;
126   Вызывает EKeys::GetAllKeys(AllKeys)
129   Вызывает InputBrushDataMap.Sort([&AllKeys](const FCommonInputKeyBrushConfiguration& A, const FCommonInputKeyBrushConfiguration& B) { return AllKeys.IndexOfByKey(A.Key) < AllKeys.IndexOfByKey(B.Key); })
134   Вызывает InputBrushDataMap.RemoveAll([](const FCommonInputKeyBrushConfiguration& A) { return A.GetInputBrush().GetResourceObject() == nullptr; })
```

<a id="sym-598342"></a>

## UCommonInputBaseControllerData::PreSave::__anon9e2ce58b0402

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 129 · function

```
UCommonInputBaseControllerData::PreSave::__anon9e2ce58b0402(const FCommonInputKeyBrushConfiguration& A, const FCommonInputKeyBrushConfiguration& B)
```

Лямбда AST · строки 129–131

```
129 Захват лямбды — [&AllKeys]
130 Возвращает AllKeys.IndexOfByKey(A.Key) < AllKeys.IndexOfByKey(B.Key)
```

<a id="sym-598343"></a>

## UCommonInputBaseControllerData::PreSave::__anon9e2ce58b0502

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 134 · function

```
UCommonInputBaseControllerData::PreSave::__anon9e2ce58b0502(const FCommonInputKeyBrushConfiguration& A)
```

Лямбда AST · строки 134–136

```
134 Захват лямбды — []
135 Возвращает A.GetInputBrush().GetResourceObject() == nullptr
```

<a id="sym-598344"></a>

## UCommonInputBaseControllerData::PostLoad

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 140 · function

```
void UCommonInputBaseControllerData::PostLoad()
```

AST · строки 140–148

```
142 Вызывает Super::PostLoad()
144 Ветка препроцессора — #if WITH_EDITOR
146   Записывает в SetButtonImageHeightTo значение 0
```

<a id="sym-598345"></a>

## UCommonInputBaseControllerData::GetRegisteredGamepads

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 150 · function

```
const TArray<FName> & UCommonInputBaseControllerData::GetRegisteredGamepads()
```

Границы Ctags · строки 150–186

```
152 Объявляет — auto GenerateRegisteredGamepads = []() { TArray<FName> RegisteredGamepads; RegisteredGamepads.Add(FCommonInputDefaults::GamepadGeneric); for (const TPair<FName, FDataDrivenPlatformInfo>& Platform : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos()) { const FName PlatformName = Platform.Key; const FDataDrivenPlatformInfo& PlatformInfo = Platform.Value; // Don't add fake platforms that are used to group real platforms to make configuration for groups of platforms // simpler. if (PlatformInfo.bIsFakePlatform) { continue; } // If the platform uses the standard keyboard for default input, ignore it, all of those platforms will use "PC" // as their target, so Windows, Linux, but not Mac. if (PlatformInfo.bDefaultInputStandardKeyboard) { continue; } // Only add platforms with dedicated gamepads. if (PlatformInfo.bHasDedicatedGamepad) { RegisteredGamepads.Add(PlatformName); } } return RegisteredGamepads; };
184 Объявляет — static TArray<FName> RegisteredGamepads = GenerateRegisteredGamepads();
185 Возвращает RegisteredGamepads
```

<a id="sym-598346"></a>

## UCommonInputBaseControllerData::GetRegisteredGamepads::__anon9e2ce58b0602

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 153 · function

```
UCommonInputBaseControllerData::GetRegisteredGamepads::__anon9e2ce58b0602()
```

Лямбда AST · строки 153–183

```
152 Захват лямбды — []
154 Объявляет — TArray<FName> RegisteredGamepads;
155 Вызывает RegisteredGamepads.Add(FCommonInputDefaults::GamepadGeneric)
157 Перебор — for (const TPair<FName, FDataDrivenPlatformInfo>& Platform : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos())
159   Объявляет — const FName PlatformName = Platform.Key;
160   Объявляет — const FDataDrivenPlatformInfo& PlatformInfo = Platform.Value;
164   Если (PlatformInfo.bIsFakePlatform)
166     Переходит к следующей итерации — continue;
171   Если (PlatformInfo.bDefaultInputStandardKeyboard)
173     Переходит к следующей итерации — continue;
177   Если (PlatformInfo.bHasDedicatedGamepad)
179     Вызывает RegisteredGamepads.Add(PlatformName)
182 Возвращает RegisteredGamepads
```

<a id="sym-598347"></a>

## UCommonInputBaseControllerData::PostEditChangeProperty

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 189 · function

```
void UCommonInputBaseControllerData::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 189–227

```
191 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
193 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
195   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UCommonInputBaseControllerData, SetButtonImageHeightTo))
197     Если (SetButtonImageHeightTo != 0)
199       Перебор — for (FCommonInputKeyBrushConfiguration& BrushConfig : InputBrushDataMap)
201         Объявляет — FVector2D NewBrushSize = BrushConfig.KeyBrush.GetImageSize();
202         Если (NewBrushSize.X != 0 && NewBrushSize.Y != 0)
204           Записывает в NewBrushSize.X значение FMath::RoundToInt(SetButtonImageHeightTo * (NewBrushSize.X / NewBrushSize.Y))
205           Записывает в NewBrushSize.Y значение SetButtonImageHeightTo
207           Вызывает BrushConfig.KeyBrush.SetImageSize(NewBrushSize)
211       Перебор — for (FCommonInputKeySetBrushConfiguration& BrushConfig : InputBrushKeySets)
213         Объявляет — FVector2D NewBrushSize = BrushConfig.KeyBrush.GetImageSize();
214         Если (NewBrushSize.X != 0 && NewBrushSize.Y != 0)
216           Записывает в NewBrushSize.X значение FMath::RoundToInt(SetButtonImageHeightTo * (NewBrushSize.X / NewBrushSize.Y))
217           Записывает в NewBrushSize.Y значение SetButtonImageHeightTo
219           Вызывает BrushConfig.KeyBrush.SetImageSize(NewBrushSize)
224     Записывает в SetButtonImageHeightTo значение 0
```

<a id="sym-598348"></a>

## UCommonInputPlatformSettings::UCommonInputPlatformSettings

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 233 · function

```
UCommonInputPlatformSettings::UCommonInputPlatformSettings()
```

AST · строки 233–241

```
235 Записывает в DefaultInputType значение ECommonInputType::Gamepad
236 Записывает в bSupportsMouseAndKeyboard значение false
237 Записывает в bSupportsGamepad значение true
238 Записывает в bCanChangeGamepadType значение true
239 Записывает в bSupportsTouch значение false
240 Записывает в DefaultGamepadName значение FCommonInputDefaults::GamepadGeneric
```

<a id="sym-598349"></a>

## UCommonInputPlatformSettings::PostLoad

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 243 · function

```
void UCommonInputPlatformSettings::PostLoad()
```

AST · строки 243–249

```
245 Вызывает Super::PostLoad()
247 Вызывает ControllerDataClasses.Reset()
248 Вызывает InitializeControllerData()
```

<a id="sym-598350"></a>

## UCommonInputPlatformSettings::InitializeControllerData

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 251 · function

```
void UCommonInputPlatformSettings::InitializeControllerData() const
```

AST · строки 251–264

```
253 Если (ControllerData.Num() != ControllerDataClasses.Num())
255   Вызывает ControllerDataClasses.Reset(ControllerData.Num())
256   Перебор — for (TSoftClassPtr<UCommonInputBaseControllerData> ControllerDataPtr : ControllerData)
258     Если (TSubclassOf<UCommonInputBaseControllerData> ControllerDataClass = ControllerDataPtr.LoadSynchronous())
260       Вызывает ControllerDataClasses.Add(ControllerDataClass)
```

<a id="sym-598351"></a>

## UCommonInputPlatformSettings::InitializePlatformDefaults

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 266 · function

```
void UCommonInputPlatformSettings::InitializePlatformDefaults()
```

AST · строки 266–289

```
268 Объявляет — const FName PlatformName = GetPlatformIniName();
269 Объявляет — const FDataDrivenPlatformInfo& PlatformInfo = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(PlatformName);
270 Если (PlatformInfo.DefaultInputType == "Gamepad")
272   Записывает в DefaultInputType значение ECommonInputType::Gamepad
274 Иначе
274   Если (PlatformInfo.DefaultInputType == "Touch")
276     Записывает в DefaultInputType значение ECommonInputType::Touch
278   Иначе
278     Если (PlatformInfo.DefaultInputType == "MouseAndKeyboard")
280       Записывает в DefaultInputType значение ECommonInputType::MouseAndKeyboard
283 Записывает в bSupportsMouseAndKeyboard значение PlatformInfo.bSupportsMouseAndKeyboard
284 Записывает в bSupportsGamepad значение PlatformInfo.bSupportsGamepad
285 Записывает в bCanChangeGamepadType значение PlatformInfo.bCanChangeGamepadType
286 Записывает в bSupportsTouch значение PlatformInfo.bSupportsTouch
288 Записывает в DefaultGamepadName значение PlatformName
```

<a id="sym-598352"></a>

## UCommonInputPlatformSettings::TryGetInputBrush

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 291 · function

```
bool UCommonInputPlatformSettings::TryGetInputBrush(FSlateBrush & OutBrush,FKey Key,ECommonInputType InputType,const FName GamepadName) const
```

AST · строки 291–304

```
293 Вызывает InitializeControllerData()
295 Перебор — for (const UCommonInputBaseControllerData* DefaultControllerData: GetControllerDataForInputType(InputType, GamepadName))
297   Если (DefaultControllerData->TryGetInputBrush(OutBrush, Key))
299     Возвращает true
303 Возвращает false
```

<a id="sym-598353"></a>

## UCommonInputPlatformSettings::TryGetInputBrush

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 306 · function

```
bool UCommonInputPlatformSettings::TryGetInputBrush(FSlateBrush & OutBrush,const TArray<FKey> & Keys,ECommonInputType InputType,const FName GamepadName) const
```

AST · строки 306–319

```
308 Вызывает InitializeControllerData()
310 Перебор — for (const UCommonInputBaseControllerData* DefaultControllerData: GetControllerDataForInputType(InputType, GamepadName))
312   Если (DefaultControllerData->TryGetInputBrush(OutBrush, Keys))
314     Возвращает true
318 Возвращает false
```

<a id="sym-598354"></a>

## UCommonInputPlatformSettings::GetControllerDataForInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 321 · function

```
TArray<const UCommonInputBaseControllerData * > UCommonInputPlatformSettings::GetControllerDataForInputType(ECommonInputType InputType,const FName GamepadName) const
```

AST · строки 321–339

```
323 Вызывает InitializeControllerData()
325 Объявляет — TArray<const UCommonInputBaseControllerData*> ControllerDataForInputType;
326 Перебор — for (const TSubclassOf<UCommonInputBaseControllerData>& ControllerDataPtr : ControllerDataClasses)
328   Объявляет — const UCommonInputBaseControllerData* DefaultControllerData = ControllerDataPtr.GetDefaultObject();
329   Если (DefaultControllerData && DefaultControllerData->InputType == InputType)
331     Если (DefaultControllerData->InputType != ECommonInputType::Gamepad || DefaultControllerData->GamepadName == GamepadName)
333       Вызывает ControllerDataForInputType.Add(DefaultControllerData)
338 Возвращает ControllerDataForInputType
```

<a id="sym-598355"></a>

## UCommonInputPlatformSettings::AddControllerDataEntry

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 341 · function

```
void UCommonInputPlatformSettings::AddControllerDataEntry(TSoftClassPtr<UCommonInputBaseControllerData> Entry)
```

AST · строки 341–358

```
343 Если (ensure(!Entry.IsNull()))
345   Вызывает ControllerData.AddUnique(Entry)
346   Если (ControllerData.Num() == (ControllerDataClasses.Num() + 1))
348     Если (TSubclassOf<UCommonInputBaseControllerData> ControllerDataClass = Entry.LoadSynchronous())
350       Вызывает ControllerDataClasses.Add(ControllerDataClass)
353   Иначе
355     Вызывает InitializeControllerData()
```

<a id="sym-598356"></a>

## UCommonInputPlatformSettings::RemoveControllerDataEntry

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 360 · function

```
void UCommonInputPlatformSettings::RemoveControllerDataEntry(TSoftClassPtr<UCommonInputBaseControllerData> Entry)
```

AST · строки 360–368

```
362 Вызывает ControllerData.RemoveAllSwap([&Entry](const TSoftClassPtr<UCommonInputBaseControllerData>& ControllerDataEntry) { return ControllerDataEntry.GetUniqueID() == Entry.GetUniqueID(); })
365 Вызывает ControllerDataClasses.RemoveAllSwap([&Entry](const TSubclassOf<UCommonInputBaseControllerData>& ControllerDataClassEntry){ return ControllerDataClassEntry.Get() == Entry.GetUniqueID(); })
```

<a id="sym-598357"></a>

## UCommonInputPlatformSettings::RemoveControllerDataEntry::__anon9e2ce58b0702

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 362 · function

```
UCommonInputPlatformSettings::RemoveControllerDataEntry::__anon9e2ce58b0702(const TSoftClassPtr<UCommonInputBaseControllerData>& ControllerDataEntry)
```

Лямбда AST · строки 362–364

```
362 Захват лямбды — [&Entry]
363 Возвращает ControllerDataEntry.GetUniqueID() == Entry.GetUniqueID()
```

<a id="sym-598358"></a>

## UCommonInputPlatformSettings::RemoveControllerDataEntry::__anon9e2ce58b0802

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 365 · function

```
UCommonInputPlatformSettings::RemoveControllerDataEntry::__anon9e2ce58b0802(const TSubclassOf<UCommonInputBaseControllerData>& ControllerDataClassEntry)
```

Лямбда AST · строки 365–367

```
365 Захват лямбды — [&Entry]
366 Возвращает ControllerDataClassEntry.Get() == Entry.GetUniqueID()
```

<a id="sym-598359"></a>

## UCommonInputPlatformSettings::GetBestGamepadNameForHardware

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 370 · function

```
FName UCommonInputPlatformSettings::GetBestGamepadNameForHardware(FName CurrentGamepadName,FName InputDeviceName,const FString & HardwareDeviceIdentifier)
```

AST · строки 370–415

```
372 Вызывает InitializeControllerData()
374 Объявляет — FName FirstMatch = NAME_None;
379 Если (ControllerDataClasses.Num() > 0)
381   Перебор — for (const TSubclassOf<UCommonInputBaseControllerData>& ControllerDataPtr : ControllerDataClasses)
383     Если (const UCommonInputBaseControllerData* DefaultControllerData = ControllerDataPtr.GetDefaultObject())
385       Объявляет — bool bThisEntryMatches = false;
386       Перебор — for (const FInputDeviceIdentifierPair& Pair : DefaultControllerData->GamepadHardwareIdMapping)
388         Если ((Pair.InputDeviceName == InputDeviceName) && (Pair.HardwareDeviceIdentifier == HardwareDeviceIdentifier))
390           Записывает в bThisEntryMatches значение true
391           Выходит из ближайшего цикла или switch — break;
395       Если (bThisEntryMatches)
397         Если (CurrentGamepadName == DefaultControllerData->GamepadName)
400           Возвращает CurrentGamepadName
403         Если (FirstMatch == NAME_None)
406           Записывает в FirstMatch значение DefaultControllerData->GamepadName
414 Возвращает FirstMatch.IsNone() ? CurrentGamepadName : FirstMatch
```

<a id="sym-598360"></a>

## UCommonInputPlatformSettings::SupportsInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 417 · function

```
bool UCommonInputPlatformSettings::SupportsInputType(ECommonInputType InputType) const
```

AST · строки 417–435

```
419 Выбор ветви — switch (InputType)
421   Ветка ECommonInputType::MouseAndKeyboard
423     Возвращает bSupportsMouseAndKeyboard
425   Ветка ECommonInputType::Gamepad
427     Возвращает bSupportsGamepad
429   Ветка ECommonInputType::Touch
431     Возвращает bSupportsTouch
434 Возвращает false
```

<a id="sym-598361"></a>

## UCommonInputPlatformSettings::PostEditChangeProperty

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 438 · function

```
void UCommonInputPlatformSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 438–443

```
440 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
442 Вызывает ControllerDataClasses.Reset()
```

<a id="sym-598362"></a>

## UCommonInputPlatformSettings::PostReloadConfig

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 446 · function

```
void UCommonInputPlatformSettings::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

AST · строки 446–451

```
448 Вызывает Super::PostReloadConfig(PropertyThatWasLoaded)
450 Вызывает ControllerDataClasses.Reset()
```

<a id="sym-598363"></a>

## FCommonInputPlatformBaseData::TryGetInputBrush

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 453 · function

```
bool FCommonInputPlatformBaseData::TryGetInputBrush(FSlateBrush & OutBrush,FKey Key,ECommonInputType InputType,const FName & GamepadName) const
```

AST · строки 453–471

```
455 Если (ControllerDataClasses.Num() > 0)
457   Перебор — for (const TSubclassOf<UCommonInputBaseControllerData>& ControllerDataPtr : ControllerDataClasses)
459     Объявляет — const UCommonInputBaseControllerData* DefaultControllerData = ControllerDataPtr.GetDefaultObject();
460     Если (DefaultControllerData && DefaultControllerData->InputType == InputType)
462       Если (DefaultControllerData->InputType != ECommonInputType::Gamepad || DefaultControllerData->GamepadName == GamepadName)
464         Возвращает DefaultControllerData->TryGetInputBrush(OutBrush, Key)
470 Возвращает false
```

<a id="sym-598364"></a>

## FCommonInputPlatformBaseData::TryGetInputBrush

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 473 · function

```
bool FCommonInputPlatformBaseData::TryGetInputBrush(FSlateBrush & OutBrush,const TArray<FKey> & Keys,ECommonInputType InputType,const FName & GamepadName) const
```

AST · строки 473–491

```
475 Если (ControllerDataClasses.Num() > 0)
477   Перебор — for (const TSubclassOf<UCommonInputBaseControllerData>& ControllerDataPtr : ControllerDataClasses)
479     Объявляет — const UCommonInputBaseControllerData* DefaultControllerData = ControllerDataPtr.GetDefaultObject();
480     Если (DefaultControllerData && DefaultControllerData->InputType == InputType)
482       Если (DefaultControllerData->InputType != ECommonInputType::Gamepad || DefaultControllerData->GamepadName == GamepadName)
484         Возвращает DefaultControllerData->TryGetInputBrush(OutBrush, Keys)
490 Возвращает false
```

<a id="sym-598365"></a>

## FCommonInputPlatformBaseData::GetRegisteredPlatforms

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 493 · function

```
const TArray<FName> & FCommonInputPlatformBaseData::GetRegisteredPlatforms()
```

Границы Ctags · строки 493–526

```
495 Объявляет — auto GenerateRegisteredPlatforms = []() { TArray<FName> RegisteredPlatforms; RegisteredPlatforms.Add(FCommonInputDefaults::PlatformPC); for (const TPair<FName, FDataDrivenPlatformInfo>& Platform : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos()) { const FName PlatformName = Platform.Key; const FDataDrivenPlatformInfo& PlatformInfo = Platform.Value; // Don't add fake platforms that are used to group real platforms to make configuration for groups of platforms // simpler. if (PlatformInfo.bIsFakePlatform) { continue; } // If the platform uses the standard keyboard for default input, ignore it, all of those platforms will use "PC" // as their target, so Windows, Linux, but not Mac. if (PlatformInfo.bDefaultInputStandardKeyboard) { continue; } RegisteredPlatforms.Add(PlatformName); } return RegisteredPlatforms; };
524 Объявляет — static TArray<FName> RegisteredPlatforms = GenerateRegisteredPlatforms();
525 Возвращает RegisteredPlatforms
```

<a id="sym-598366"></a>

## FCommonInputPlatformBaseData::GetRegisteredPlatforms::__anon9e2ce58b0902

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 496 · function

```
FCommonInputPlatformBaseData::GetRegisteredPlatforms::__anon9e2ce58b0902()
```

Лямбда AST · строки 496–523

```
495 Захват лямбды — []
497 Объявляет — TArray<FName> RegisteredPlatforms;
498 Вызывает RegisteredPlatforms.Add(FCommonInputDefaults::PlatformPC)
500 Перебор — for (const TPair<FName, FDataDrivenPlatformInfo>& Platform : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos())
502   Объявляет — const FName PlatformName = Platform.Key;
503   Объявляет — const FDataDrivenPlatformInfo& PlatformInfo = Platform.Value;
507   Если (PlatformInfo.bIsFakePlatform)
509     Переходит к следующей итерации — continue;
514   Если (PlatformInfo.bDefaultInputStandardKeyboard)
516     Переходит к следующей итерации — continue;
519   Вызывает RegisteredPlatforms.Add(PlatformName)
522 Возвращает RegisteredPlatforms
```

<a id="sym-598367"></a>

## FCommonInputBase::GetCurrentPlatformName

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 528 · function

```
FName FCommonInputBase::GetCurrentPlatformName()
```

AST · строки 528–535

```
530 Ветка препроцессора — #if defined(UE_COMMONINPUT_PLATFORM_TYPE)
531   Возвращает FName(UE_STRINGIZE(UE_COMMONINPUT_PLATFORM_TYPE))
532   Ветка препроцессора — #else
533     Возвращает FCommonInputDefaults::PlatformPC
```

<a id="sym-598368"></a>

## FCommonInputBase::GetInputSettings

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 537 · function

```
UCommonInputSettings * FCommonInputBase::GetInputSettings()
```

AST · строки 537–540

```
539 Возвращает &ICommonInputModule::GetSettings()
```

<a id="sym-598369"></a>

## FCommonInputBase::GetCurrentPlatformDefaults

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputBaseTypes.cpp, строка 542 · function

```
void FCommonInputBase::GetCurrentPlatformDefaults(ECommonInputType & OutDefaultInputType,FName & OutDefaultGamepadName)
```

AST · строки 542–546

```
544 Записывает в OutDefaultInputType значение UCommonInputPlatformSettings::Get()->GetDefaultInputType()
545 Записывает в OutDefaultGamepadName значение UCommonInputPlatformSettings::Get()->GetDefaultGamepadName()
```

<a id="sym-598370"></a>

## FCommonInputModule::FCommonInputModule

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputModule.cpp, строка 18 · prototype

```
FCommonInputModule::FCommonInputModule()
```

[Разбор связанной реализации](symbols-0599.md#sym-598375)

<a id="sym-598371"></a>

## FCommonInputModule::StartupModule

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputModule.cpp, строка 19 · prototype

```
void FCommonInputModule::StartupModule()
```

[Разбор связанной реализации](symbols-0599.md#sym-598376)

<a id="sym-598372"></a>

## FCommonInputModule::ShutdownModule

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputModule.cpp, строка 20 · prototype

```
void FCommonInputModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0599.md#sym-598378)

<a id="sym-598373"></a>

## FCommonInputModule::GetSettingsInstance

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputModule.cpp, строка 23 · prototype

```
UCommonInputSettings * FCommonInputModule::GetSettingsInstance() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598379)

<a id="sym-598374"></a>

## FCommonInputModule::CreateInputSettings

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputModule.cpp, строка 26 · prototype

```
void FCommonInputModule::CreateInputSettings()
```

[Разбор связанной реализации](symbols-0599.md#sym-598377)

<a id="sym-598375"></a>

## FCommonInputModule::FCommonInputModule

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputModule.cpp, строка 32 · function

```
FCommonInputModule::FCommonInputModule()
```

Выполняет присваивание CommonInputSettings из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в CommonInputSettings значение nullptr
```

<a id="sym-598376"></a>

## FCommonInputModule::StartupModule

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputModule.cpp, строка 37 · function

```
void FCommonInputModule::StartupModule()
```

Передаёт управление CreateInputSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает CreateInputSettings()
```

<a id="sym-598377"></a>

## FCommonInputModule::CreateInputSettings

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputModule.cpp, строка 42 · function

```
void FCommonInputModule::CreateInputSettings()
```

AST · строки 42–63

```
44 Записывает в CommonInputSettings значение NewObject<UCommonInputSettings>(GetTransientPackage(), UCommonInputSettings::StaticClass())
45 Вызывает check(CommonInputSettings)
46 Вызывает CommonInputSettings->AddToRoot()
48 Ветка препроцессора — #if WITH_EDITOR
51   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
```

<a id="sym-598378"></a>

## FCommonInputModule::ShutdownModule

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputModule.cpp, строка 65 · function

```
void FCommonInputModule::ShutdownModule()
```

AST · строки 65–82

```
67 Ветка препроцессора — #if WITH_EDITOR
69   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
71   Если (SettingsModule != nullptr)
73     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "CommonInput")
77 Если (!GExitPurge)
79   Вызывает CommonInputSettings->RemoveFromRoot()
81 Записывает в CommonInputSettings значение nullptr
```

<a id="sym-598379"></a>

## FCommonInputModule::GetSettingsInstance

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputModule.cpp, строка 84 · function

```
UCommonInputSettings * FCommonInputModule::GetSettingsInstance() const
```

AST · строки 84–87

```
86 Возвращает CommonInputSettings
```

<a id="sym-598380"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputModule.cpp, строка 89 · prototype

```
IMPLEMENT_MODULE(FCommonInputModule,CommonInput)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-598381"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputModule.cpp, строка 91 · prototype

```
DEFINE_LOG_CATEGORY(LogCommonInput)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-598382"></a>

## FCommonInputPreprocessor::FCommonInputPreprocessor

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPreprocessor.cpp, строка 40 · function

```
FCommonInputPreprocessor::FCommonInputPreprocessor(UCommonInputSubsystem & InCommonInputSubsystem)
```

AST · строки 40–48

```
41 Инициализирует — : InputSubsystem(InCommonInputSubsystem) , bIgnoreNextMove(false)
44 Цикл — for (uint8 InputTypeIndex = 0; InputTypeIndex < (uint8)ECommonInputType::Count; InputTypeIndex++)
46   Записывает в InputMethodPermissions[InputTypeIndex] значение false
```

<a id="sym-598383"></a>

## FCommonInputPreprocessor::Tick

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPreprocessor.cpp, строка 50 · function

```
void FCommonInputPreprocessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-598384"></a>

## FCommonInputPreprocessor::HandleKeyDownEvent

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPreprocessor.cpp, строка 54 · function

```
bool FCommonInputPreprocessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 54–67

```
56 Объявляет — const ECommonInputType InputType = GetInputType(InKeyEvent.GetKey());
57 Если (IsRelevantInput(SlateApp, InKeyEvent, InputType))
59   Если (IsInputMethodBlocked(InputType))
61     Возвращает true
64   Вызывает RefreshCurrentInputMethod(InputType)
66 Возвращает false
```

<a id="sym-598385"></a>

## FCommonInputPreprocessor::HandleAnalogInputEvent

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPreprocessor.cpp, строка 69 · function

```
bool FCommonInputPreprocessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 69–73

```
71 Объявляет — const ECommonInputType InputType = GetInputType(InAnalogInputEvent.GetKey());
72 Возвращает IsRelevantInput(SlateApp, InAnalogInputEvent, InputType) && IsInputMethodBlocked(InputType)
```

<a id="sym-598386"></a>

## FCommonInputPreprocessor::HandleMouseMoveEvent

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPreprocessor.cpp, строка 75 · function

```
bool FCommonInputPreprocessor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & InPointerEvent)
```

AST · строки 75–96

```
77 Объявляет — const ECommonInputType InputType = GetInputType(InPointerEvent);
78 Если (IsRelevantInput(SlateApp, InPointerEvent, InputType))
80   Если (bIgnoreNextMove)
82     Записывает в bIgnoreNextMove значение false
84   Иначе
84     Если (!InPointerEvent.GetCursorDelta().IsNearlyZero())
86       Если (IsInputMethodBlocked(InputType))
88         Возвращает true
91       Вызывает RefreshCurrentInputMethod(InputType)
95 Возвращает false
```

<a id="sym-598387"></a>

## FCommonInputPreprocessor::HandleMouseButtonDownEvent

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPreprocessor.cpp, строка 98 · function

```
bool FCommonInputPreprocessor::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & InPointerEvent)
```

AST · строки 98–110

```
100 Объявляет — const ECommonInputType InputType = GetInputType(InPointerEvent);
101 Если (IsRelevantInput(SlateApp, InPointerEvent, InputType))
103   Если (IsInputMethodBlocked(InputType))
105     Возвращает true
107   Вызывает RefreshCurrentInputMethod(InputType)
109 Возвращает false
```

<a id="sym-598388"></a>

## FCommonInputPreprocessor::HandleMouseButtonDoubleClickEvent

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPreprocessor.cpp, строка 112 · function

```
bool FCommonInputPreprocessor::HandleMouseButtonDoubleClickEvent(FSlateApplication & SlateApp,const FPointerEvent & InPointerEvent)
```

AST · строки 112–124

```
114 Объявляет — const ECommonInputType InputType = GetInputType(InPointerEvent);
115 Если (IsRelevantInput(SlateApp, InPointerEvent, InputType))
117   Если (IsInputMethodBlocked(InputType))
119     Возвращает true
121   Вызывает RefreshCurrentInputMethod(InputType)
123 Возвращает false
```

<a id="sym-598389"></a>

## FCommonInputPreprocessor::HandleMouseWheelOrGestureEvent

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPreprocessor.cpp, строка 126 · function

```
bool FCommonInputPreprocessor::HandleMouseWheelOrGestureEvent(FSlateApplication & SlateApp,const FPointerEvent & InWheelEvent,const FPointerEvent * InGestureEvent)
```

AST · строки 126–143

```
128 Объявляет — const FPointerEvent& EventToConsider = InGestureEvent ? *InGestureEvent : InWheelEvent;
129 Объявляет — const ECommonInputType InputType = GetInputType(EventToConsider);
130 Если (IsRelevantInput(SlateApp, EventToConsider, InputType))
132   Если (IsInputMethodBlocked(InputType))
134     Возвращает true
137   Если (CVarShouldMouseWheelAndGestureRefreshInputMethod.GetValueOnGameThread())
139     Вызывает RefreshCurrentInputMethod(InputType)
142 Возвращает false
```

<a id="sym-598390"></a>

## FCommonInputPreprocessor::SetInputTypeFilter

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPreprocessor.cpp, строка 145 · function

```
void FCommonInputPreprocessor::SetInputTypeFilter(ECommonInputType InputType,FName InReason,bool InFilter)
```

AST · строки 145–157

```
147 Объявляет — TMap<FName, bool>& Reasons = FilterInputTypeWithReasons[(uint8)InputType];
148 Вызывает Reasons.Add(InReason, InFilter)
150 Объявляет — bool ComputedFilter = false;
151 Перебор — for (const auto& Entry : Reasons)
153   Обновляет ComputedFilter операцией |= с Entry.Value
156 Записывает в InputMethodPermissions[(uint8)InputType] значение ComputedFilter
```

<a id="sym-598391"></a>

## FCommonInputPreprocessor::IsInputMethodBlocked

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPreprocessor.cpp, строка 159 · function

```
bool FCommonInputPreprocessor::IsInputMethodBlocked(ECommonInputType InputType) const
```

AST · строки 159–162

```
161 Возвращает InputMethodPermissions[(uint8)InputType]
```

<a id="sym-598392"></a>

## FCommonInputPreprocessor::IsRelevantInput

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPreprocessor.cpp, строка 164 · function

```
bool FCommonInputPreprocessor::IsRelevantInput(FSlateApplication & SlateApp,const FInputEvent & InputEvent,const ECommonInputType DesiredInputType)
```

AST · строки 164–194

```
166 Ветка препроцессора — #if WITH_EDITOR
171   Если (GIntraFrameDebuggingGameThread)
173     Возвращает false
177 Если (SlateApp.IsActive() || SlateApp.GetHandleDeviceInputWhenApplicationNotActive() || (ICommonInputModule::GetSettings().GetAllowOutOfFocusDeviceInput() && DesiredInputType == ECommonInputType::Gamepad))
181   Объявляет — const ULocalPlayer& LocalPlayer = *InputSubsystem.GetLocalPlayerChecked();
182   Объявляет — int32 ControllerId = LocalPlayer.GetControllerId();
184   Ветка препроцессора — #if WITH_EDITOR
188     Вызывает GEngine->RemapGamepadControllerIdForPIE(LocalPlayer.ViewportClient, ControllerId)
190   Возвращает ControllerId == InputEvent.GetUserIndex()
193 Возвращает false
```

<a id="sym-598393"></a>

## FCommonInputPreprocessor::RefreshCurrentInputMethod

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPreprocessor.cpp, строка 196 · function

```
void FCommonInputPreprocessor::RefreshCurrentInputMethod(ECommonInputType InputMethod)
```

AST · строки 196–266

```
198 Ветка препроцессора — #if WITH_EDITOR
200   Объявляет — const ULocalPlayer& LocalPlayer = *InputSubsystem.GetLocalPlayerChecked();
201   Объявляет — bool bCanApplyInputMethodUpdate = false;
202   Если (LocalPlayer.ViewportClient)
204     Объявляет — TSharedPtr<FSlateUser> SlateUser = FSlateApplication::Get().GetUser(LocalPlayer.GetControllerId());
205     Если (ensure(SlateUser))
207       Объявляет — bool bRoutingGamepadToNextPlayer = false;
208       Если (!GetDefault<ULevelEditorPlaySettings>()->GetRouteGamepadToSecondWindow(bRoutingGamepadToNextPlayer))
212         Записывает в bRoutingGamepadToNextPlayer значение false
215       Если (SlateUser->IsWidgetInFocusPath(LocalPlayer.ViewportClient->GetGameViewportWidget()))
219         Если (InputMethod != ECommonInputType::Gamepad || !bRoutingGamepadToNextPlayer)
221           Записывает в bCanApplyInputMethodUpdate значение true
224       Иначе
224         Если (InputMethod == ECommonInputType::Gamepad)
226           Записывает в bCanApplyInputMethodUpdate значение bRoutingGamepadToNextPlayer
230   Если (!bCanApplyInputMethodUpdate)
232     Завершает вызов без значения
236 Вызывает InputSubsystem.SetCurrentInputType(InputMethod)
239 Если (InputMethod == ECommonInputType::Gamepad && ICommonInputModule::GetSettings().GetEnableAutomaticGamepadTypeDetection() && UCommonInputPlatformSettings::Get()->CanChangeGamepadType())
243   Объявляет — const ULocalPlayer* LP = InputSubsystem.GetLocalPlayer<ULocalPlayer>();
244   Объявляет — const UInputDeviceSubsystem* DeviceSubsystem = UInputDeviceSubsystem::Get();
246   Если (LP && DeviceSubsystem)
248     Объявляет — const FHardwareDeviceIdentifier DeviceScope = DeviceSubsystem->GetMostRecentlyUsedHardwareDevice(LP->GetPlatformUserId());
249     Объявляет — const FString HardwareDeviceIdentifierString = DeviceScope.HardwareDeviceIdentifier.ToString();
250     Если ((DeviceScope.InputClassName != LastSeenGamepadInputDeviceName) || (HardwareDeviceIdentifierString != LastSeenGamepadHardwareDeviceIdentifier))
252       Записывает в LastSeenGamepadInputDeviceName значение DeviceScope.InputClassName
253       Записывает в LastSeenGamepadHardwareDeviceIdentifier значение HardwareDeviceIdentifierString
255       Объявляет — const FName GamepadInputType = InputSubsystem.GetCurrentGamepadName();
256       Объявляет — const FName BestGamepadType = UCommonInputPlatformSettings::Get()->GetBestGamepadNameForHardware(GamepadInputType, DeviceScope.InputClassName, HardwareDeviceIdentifierString);
257       Если (BestGamepadType != GamepadInputType)
259         Вызывает UE_LOGF(LogCommonInput, Log, "UCommonInputSubsystem: Autodetect changed GamepadInputType to %ls", *BestGamepadType.ToString())
260         Вызывает InputSubsystem.SetGamepadInputType(BestGamepadType)
261         Вызывает OnGamepadChangeDetected.Broadcast(BestGamepadType)
```

<a id="sym-598394"></a>

## FCommonInputPreprocessor::GetInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPreprocessor.cpp, строка 268 · function

```
ECommonInputType FCommonInputPreprocessor::GetInputType(const FKey & Key)
```

AST · строки 268–282

```
271 Если (Key.IsGamepadKey() || InputSubsystem.GetIsGamepadSimulatedClick())
273   Если (UCommonInputSubsystem::IsMobileGamepadKey(Key))
275     Возвращает ECommonInputType::Touch
278   Возвращает ECommonInputType::Gamepad
281 Возвращает ECommonInputType::MouseAndKeyboard
```

<a id="sym-598395"></a>

## FCommonInputPreprocessor::GetInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPreprocessor.cpp, строка 284 · function

```
ECommonInputType FCommonInputPreprocessor::GetInputType(const FPointerEvent & PointerEvent)
```

AST с фрагментами · строки 284–305

```
286 Ветка препроцессора — #if !UE_BUILD_SHIPPING
287   Объявляет — const ULocalPlayer& LocalPlayer = *InputSubsystem.GetLocalPlayerChecked();
290 Если (PointerEvent.IsTouchEvent())
292   Возвращает ECommonInputType::Touch
294 Иначе
294   Если (InputSubsystem.GetIsGamepadSimulatedClick())
296     Возвращает ECommonInputType::Gamepad
298 Ветка препроцессора — #if !UE_BUILD_SHIPPING
299   Объявляет — else if ((LocalPlayer.ViewportClient && LocalPlayer.ViewportClient->GetUseMouseForTouch()) || FSlateApplication::Get().IsFakingTouchEvents())
301   Возвращает ECommonInputType::Touch
304 Возвращает ECommonInputType::MouseAndKeyboard
```

<a id="sym-598396"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputPrivate.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCommonInput,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-598397"></a>

## UCommonInputSettings::UCommonInputSettings

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSettings.cpp, строка 15 · function

```
UCommonInputSettings::UCommonInputSettings(const FObjectInitializer & Initializer)
```

AST · строки 15–20

```
16 Инициализирует — : Super(Initializer) , bInputDataLoaded(false)
19 Вызывает PlatformInput.Initialize(UCommonInputPlatformSettings::StaticClass())
```

<a id="sym-598398"></a>

## UCommonInputSettings::LoadData

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSettings.cpp, строка 22 · function

```
void UCommonInputSettings::LoadData()
```

AST · строки 22–26

```
24 Вызывает LoadInputData()
25 Вызывает LoadActionDomainTable()
```

<a id="sym-598399"></a>

## UCommonInputSettings::PostEditChangeProperty

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSettings.cpp, строка 29 · function

```
void UCommonInputSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 29–34

```
31 Записывает в bInputDataLoaded значение false
32 Записывает в bActionDomainTableLoaded значение false
33 Вызывает LoadData()
```

<a id="sym-598400"></a>

## UCommonInputSettings::LoadInputData

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSettings.cpp, строка 37 · function

```
void UCommonInputSettings::LoadInputData()
```

AST · строки 37–68

```
39 Если (!bInputDataLoaded)
43   Объявляет — const bool bIsDisregardForGC = GUObjectArray.IsDisregardForGC(this);
45   Записывает в InputDataClass значение InputData.LoadSynchronous()
46   Если (InputDataClass)
48     Если (bIsDisregardForGC)
50       Вызывает InputDataClass->AddToRoot()
66   Записывает в bInputDataLoaded значение true
```

<a id="sym-598401"></a>

## UCommonInputSettings::LoadActionDomainTable

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSettings.cpp, строка 70 · function

```
void UCommonInputSettings::LoadActionDomainTable()
```

AST · строки 70–89

```
72 Если (!bActionDomainTableLoaded)
76   Объявляет — const bool bIsDisregardForGC = GUObjectArray.IsDisregardForGC(this);
78   Записывает в ActionDomainTablePtr значение ActionDomainTable.LoadSynchronous()
79   Если (ActionDomainTablePtr)
81     Если (bIsDisregardForGC)
83       Вызывает ActionDomainTablePtr->AddToRoot()
87   Записывает в bActionDomainTableLoaded значение true
```

<a id="sym-598402"></a>

## UCommonInputSettings::ValidateData

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSettings.cpp, строка 91 · function

```
void UCommonInputSettings::ValidateData()
```

AST · строки 91–109

```
93 Обновляет bInputDataLoaded операцией &= с !InputData.IsPending()
104 Ветка препроцессора — #if !WITH_EDITOR
105   Вызывает UE_CLOGF(!bInputDataLoaded, LogCommonInput, Warning, "Trying to access unloaded CommmonInputSettings data. This may force a sync load.")
108 Вызывает LoadData()
```

<a id="sym-598403"></a>

## UCommonInputSettings::GetDefaultClickAction

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSettings.cpp, строка 111 · function

```
FDataTableRowHandle UCommonInputSettings::GetDefaultClickAction() const
```

AST · строки 111–123

```
113 Вызывает ensure(bInputDataLoaded)
115 Если (InputDataClass)
117   Если (const UCommonUIInputData* InputDataPtr = InputDataClass.GetDefaultObject())
119     Возвращает InputDataPtr->DefaultClickAction
122 Возвращает FDataTableRowHandle()
```

<a id="sym-598404"></a>

## UCommonInputSettings::GetDefaultBackAction

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSettings.cpp, строка 125 · function

```
FDataTableRowHandle UCommonInputSettings::GetDefaultBackAction() const
```

AST · строки 125–137

```
127 Вызывает ensure(bInputDataLoaded)
129 Если (InputDataClass)
131   Если (const UCommonUIInputData* InputDataPtr = InputDataClass.GetDefaultObject())
133     Возвращает InputDataPtr->DefaultBackAction
136 Возвращает FDataTableRowHandle()
```

<a id="sym-598405"></a>

## UCommonInputSettings::GetDefaultHoldData

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSettings.cpp, строка 139 · function

```
TSubclassOf<UCommonUIHoldData> UCommonInputSettings::GetDefaultHoldData() const
```

AST · строки 139–150

```
141 Если (InputDataClass)
143   Если (const UCommonUIInputData* InputDataPtr = InputDataClass.GetDefaultObject())
145     Объявляет — TSubclassOf<UCommonUIHoldData> DefaultHoldDataLoaded = InputDataPtr->DefaultHoldData.LoadSynchronous();
146     Возвращает DefaultHoldDataLoaded
149 Возвращает nullptr
```

<a id="sym-598406"></a>

## UCommonInputSettings::GetEnhancedInputClickAction

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSettings.cpp, строка 152 · function

```
UInputAction * UCommonInputSettings::GetEnhancedInputClickAction() const
```

AST · строки 152–161

```
154 Вызывает ensureMsgf(bInputDataLoaded, TEXT("Warning, CommonUI input data not loaded."))
156 Если (InputDataClass && IsEnhancedInputSupportEnabled())
158   Возвращает InputDataClass.GetDefaultObject()->EnhancedInputClickAction
160 Возвращает nullptr
```

<a id="sym-598407"></a>

## UCommonInputSettings::GetEnhancedInputBackAction

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSettings.cpp, строка 163 · function

```
UInputAction * UCommonInputSettings::GetEnhancedInputBackAction() const
```

AST · строки 163–172

```
165 Вызывает ensureMsgf(bInputDataLoaded, TEXT("Warning, CommonUI input data not loaded."))
167 Если (InputDataClass && IsEnhancedInputSupportEnabled())
169   Возвращает InputDataClass.GetDefaultObject()->EnhancedInputBackAction
171 Возвращает nullptr
```

<a id="sym-598408"></a>

## UCommonInputSettings::IsEnhancedInputSupportEnabled

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSettings.cpp, строка 174 · function

```
bool UCommonInputSettings::IsEnhancedInputSupportEnabled()
```

AST · строки 174–178

```
176 Объявляет — static bool bEnabled = ICommonInputModule::Get().GetSettings().GetEnableEnhancedInputSupport();
177 Возвращает bEnabled
```

<a id="sym-598409"></a>

## UCommonInputSettings::PostInitProperties

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSettings.cpp, строка 180 · function

```
void UCommonInputSettings::PostInitProperties()
```

AST · строки 180–232

```
182 Вызывает Super::PostInitProperties()
184 Ветка препроцессора — #if WITH_EDITOR
185   Если (CommonInputPlatformData_DEPRECATED.Num())
187     Перебор — for (const auto& PlatformData : CommonInputPlatformData_DEPRECATED)
189       Объявляет — const FCommonInputPlatformBaseData& OriginalData = PlatformData.Value;
191       Если (UCommonInputPlatformSettings* Settings = UPlatformSettingsManager::Get().GetSettingsForPlatform<UCommonInputPlatformSettings>(PlatformData.Key))
193         Записывает в Settings->bSupportsMouseAndKeyboard значение OriginalData.bSupportsMouseAndKeyboard
194         Записывает в Settings->bSupportsGamepad значение OriginalData.bSupportsGamepad
195         Записывает в Settings->bSupportsTouch значение OriginalData.bSupportsTouch
196         Записывает в Settings->bCanChangeGamepadType значение OriginalData.bCanChangeGamepadType
197         Записывает в Settings->DefaultGamepadName значение OriginalData.DefaultGamepadName
198         Записывает в Settings->DefaultInputType значение OriginalData.DefaultInputType
199         Записывает в Settings->ControllerData значение OriginalData.ControllerData
201         Вызывает Settings->TryUpdateDefaultConfigFile()
203       Иначе
203         Если (PlatformData.Key == FCommonInputDefaults::PlatformPC)
205           Объявляет — TArray<UCommonInputPlatformSettings*> PCPlatforms;
206           Вызывает PCPlatforms.Add(UPlatformSettingsManager::Get().GetSettingsForPlatform<UCommonInputPlatformSettings>("Windows"))
207           Вызывает PCPlatforms.Add(UPlatformSettingsManager::Get().GetSettingsForPlatform<UCommonInputPlatformSettings>("WinGDK"))
208           Вызывает PCPlatforms.Add(UPlatformSettingsManager::Get().GetSettingsForPlatform<UCommonInputPlatformSettings>("Linux"))
210           Перебор — for (UCommonInputPlatformSettings* PCPlatform : PCPlatforms)
212             Если (PCPlatform)
214               Записывает в PCPlatform->bSupportsMouseAndKeyboard значение OriginalData.bSupportsMouseAndKeyboard
215               Записывает в PCPlatform->bSupportsGamepad значение OriginalData.bSupportsGamepad
216               Записывает в PCPlatform->bSupportsTouch значение OriginalData.bSupportsTouch
217               Записывает в PCPlatform->bCanChangeGamepadType значение OriginalData.bCanChangeGamepadType
218               Записывает в PCPlatform->DefaultGamepadName значение OriginalData.DefaultGamepadName
219               Записывает в PCPlatform->DefaultInputType значение OriginalData.DefaultInputType
220               Записывает в PCPlatform->ControllerData значение OriginalData.ControllerData
222               Вызывает PCPlatform->TryUpdateDefaultConfigFile()
228     Вызывает CommonInputPlatformData_DEPRECATED.Reset()
229     Вызывает TryUpdateDefaultConfigFile()
```

<a id="sym-598410"></a>

## UCommonInputSubsystem::Get

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 58 · function

```
UCommonInputSubsystem * UCommonInputSubsystem::Get(const ULocalPlayer * LocalPlayer)
```

AST · строки 58–61

```
60 Возвращает LocalPlayer ? LocalPlayer->GetSubsystem<UCommonInputSubsystem>() : nullptr
```

<a id="sym-598411"></a>

## UCommonInputSubsystem::UCommonInputSubsystem

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 63 · function

```
UCommonInputSubsystem::UCommonInputSubsystem()
```

AST · строки 63–66

```
64 Пустое тело функции.
```

<a id="sym-598412"></a>

## UCommonInputSubsystem::Initialize

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 68 · function

```
void UCommonInputSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 68–111

```
70 Вызывает Super::Initialize(Collection)
74 Вызывает Collection.InitializeDependency<UEnhancedInputLocalPlayerSubsystem>()
76 Вызывает FCommonInputBase::GetInputSettings()->LoadData()
78 Объявляет — const UCommonInputPlatformSettings* Settings = UPlatformSettingsManager::Get().GetSettingsForPlatform<UCommonInputPlatformSettings>();
80 Записывает в GamepadInputType значение Settings->GetDefaultGamepadName()
81 Записывает в RawInputType значение Settings->GetDefaultInputType()
82 Записывает в CurrentInputType значение RawInputType
84 Записывает в CommonInputPreprocessor значение MakeInputProcessor()
85 Если (FSlateApplication::IsInitialized())
87   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(CommonInputPreprocessor, EInputPreProcessorType::PreGame)
90 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UCommonInputSubsystem::Tick), 0.1f)
92 Вызывает CVarInputKeysVisible->SetOnChangedCallback(FConsoleVariableDelegate::CreateUObject(this, &UCommonInputSubsystem::ShouldShowInputKeysChanged))
94 Вызывает SetActionDomainTable(FCommonInputBase::GetInputSettings()->GetActionDomainTable())
96 Если (FSlateApplication::IsInitialized())
98   Если (GenericApplication* GenericApplication = FSlateApplication::Get().GetPlatformApplication().Get())
100     Если (!GenericApplication->OnVirtualKeyboardShown().IsBoundToObject(this))
102       Вызывает GenericApplication->OnVirtualKeyboardShown().AddUObject(this, &ThisClass::HandleOnVirtualKeyboardShown)
105     Если (!GenericApplication->OnVirtualKeyboardHidden().IsBoundToObject(this))
107       Вызывает GenericApplication->OnVirtualKeyboardHidden().AddUObject(this, &ThisClass::HandleOnVirtualKeyboardHidden)
```

<a id="sym-598413"></a>

## UCommonInputSubsystem::Deinitialize

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 113 · function

```
void UCommonInputSubsystem::Deinitialize()
```

AST · строки 113–132

```
115 Вызывает Super::Deinitialize()
116 Если (FSlateApplication::IsInitialized())
118   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(CommonInputPreprocessor)
120 Вызывает CommonInputPreprocessor.Reset()
122 Вызывает FTSTicker::RemoveTicker(TickHandle)
124 Если (FSlateApplication::IsInitialized())
126   Если (GenericApplication* GenericApplication = FSlateApplication::Get().GetPlatformApplication().Get())
128     Вызывает GenericApplication->OnVirtualKeyboardShown().RemoveAll(this)
129     Вызывает GenericApplication->OnVirtualKeyboardHidden().RemoveAll(this)
```

<a id="sym-598414"></a>

## UCommonInputSubsystem::GetOnGamepadChangeDetected

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 134 · function

```
FGamepadChangeDetectedEvent & UCommonInputSubsystem::GetOnGamepadChangeDetected()
```

Границы Ctags · строки 134–137

```
136 Возвращает CommonInputPreprocessor->OnGamepadChangeDetected
```

<a id="sym-598415"></a>

## UCommonInputSubsystem::SetInputTypeFilter

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 139 · function

```
void UCommonInputSubsystem::SetInputTypeFilter(ECommonInputType InputType,FName Reason,bool Filter)
```

Передаёт управление CommonInputPreprocessor->SetInputTypeFilter с аргументами InputType, Reason, Filter. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает CommonInputPreprocessor->SetInputTypeFilter(InputType, Reason, Filter)
```

<a id="sym-598416"></a>

## UCommonInputSubsystem::GetInputTypeFilter

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 144 · function

```
bool UCommonInputSubsystem::GetInputTypeFilter(ECommonInputType InputType) const
```

Возвращает результат CommonInputPreprocessor->IsInputMethodBlocked с аргументами InputType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает CommonInputPreprocessor->IsInputMethodBlocked(InputType)
```

<a id="sym-598417"></a>

## UCommonInputSubsystem::AddOrRemoveInputTypeLock

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 149 · function

```
void UCommonInputSubsystem::AddOrRemoveInputTypeLock(FName InReason,ECommonInputType InInputType,bool bAddLock)
```

AST · строки 149–186

```
152 Если (bAddLock && PlatformSupportsInputType(InInputType))
154   Объявляет — ECommonInputType& CurrentValue = CurrentInputLocks.FindOrAdd(InReason);
155   Записывает в CurrentValue значение InInputType
157   Вызывает UE_LOGF(LogCommonInput, Log, "Adding Input Method Lock: %ls - %d", *InReason.ToString(), (int32)InInputType)
159 Иначе
161   Вызывает CurrentInputLocks.Remove(InReason)
163   Вызывает UE_LOGF(LogCommonInput, Log, "Removing Input Method Lock: %ls - %d", *InReason.ToString(), (int32)InInputType)
166 Объявляет — int32 ComputedInputLock = INDEX_NONE;
167 Перебор — for (const TPair<FName, ECommonInputType>& Entry : CurrentInputLocks)
170   Если (((int32)Entry.Value) > ComputedInputLock)
172     Записывает в ComputedInputLock значение (int32)Entry.Value
176 Если (ComputedInputLock == INDEX_NONE)
178   Вызывает CurrentInputLock.Reset()
180 Иначе
182   Записывает в CurrentInputLock значение (ECommonInputType)ComputedInputLock
185 Вызывает RecalculateCurrentInputType()
```

<a id="sym-598418"></a>

## UCommonInputSubsystem::IsInputMethodActive

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 188 · function

```
bool UCommonInputSubsystem::IsInputMethodActive(ECommonInputType InputMethod) const
```

AST · строки 188–191

```
190 Возвращает GetCurrentInputType() == InputMethod
```

<a id="sym-598419"></a>

## UCommonInputSubsystem::HadAnyChangeOfInputMethodInTheLastThrashingWindow

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 193 · function

```
bool UCommonInputSubsystem::HadAnyChangeOfInputMethodInTheLastThrashingWindow() const
```

AST · строки 193–198

```
195 Объявляет — const UCommonInputSettings& InputSettings = ICommonInputModule::GetSettings();
196 Объявляет — const double ChangeDelta = (FPlatformTime::Seconds() - LastInputMethodChangeTime);
197 Возвращает ChangeDelta < InputSettings.GetInputMethodThrashingWindowInSeconds()
```

<a id="sym-598420"></a>

## UCommonInputSubsystem::MakeInputProcessor

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 200 · function

```
TSharedPtr<FCommonInputPreprocessor> UCommonInputSubsystem::MakeInputProcessor()
```

AST · строки 200–203

```
202 Возвращает MakeShared<FCommonInputPreprocessor>(*this)
```

<a id="sym-598421"></a>

## UCommonInputSubsystem::LockInput

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 205 · function

```
ECommonInputType UCommonInputSubsystem::LockInput(ECommonInputType InputToLock) const
```

Возвращает результат CurrentInputLock.Get с аргументами InputToLock. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает CurrentInputLock.Get(InputToLock)
```

<a id="sym-598422"></a>

## UCommonInputSubsystem::GetCurrentInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 210 · function

```
ECommonInputType UCommonInputSubsystem::GetCurrentInputType() const
```

AST · строки 210–213

```
212 Возвращает CurrentInputType
```

<a id="sym-598423"></a>

## UCommonInputSubsystem::GetDefaultInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 215 · function

```
ECommonInputType UCommonInputSubsystem::GetDefaultInputType() const
```

AST · строки 215–218

```
217 Возвращает UCommonInputPlatformSettings::Get()->GetDefaultInputType()
```

<a id="sym-598424"></a>

## UCommonInputSubsystem::BroadcastInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 220 · function

```
void UCommonInputSubsystem::BroadcastInputMethodChanged()
```

AST · строки 220–231

```
222 Если (UWorld* World = GetWorld())
224   Если (!World->bIsTearingDown)
226     Вызывает OnInputMethodChangedNative.Broadcast(CurrentInputType)
227     Вызывает OnInputMethodChanged.Broadcast(CurrentInputType)
228     Записывает в LastInputMethodChangeTime значение FPlatformTime::Seconds()
```

<a id="sym-598425"></a>

## UCommonInputSubsystem::CheckForInputMethodThrashing

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 233 · function

```
bool UCommonInputSubsystem::CheckForInputMethodThrashing(ECommonInputType NewInputType)
```

AST · строки 233–281

```
235 Объявляет — UCommonInputSettings& InputSettings = ICommonInputModule::GetSettings();
238 Если (InputSettings.GetEnableInputMethodThrashingProtection())
240   Объявляет — const double Now = FPlatformTime::Seconds();
242   Если (LastTimeInputMethodThrashingBegan + InputSettings.GetInputMethodThrashingCooldownInSeconds() > Now)
244     Возвращает true
246   Иначе
246     Если (CurrentInputLocks.Contains(TEXT("InputMethodThrashing")))
249       Вызывает AddOrRemoveInputTypeLock(TEXT("InputMethodThrashing"), ECommonInputType::MouseAndKeyboard, false)
252   Выбор ветви — switch (NewInputType)
254     Ветка ECommonInputType::Gamepad
255     Ветка ECommonInputType::MouseAndKeyboard
256       Выходит из ближайшего цикла или switch — break;
257     Ветка default
259       Записывает в NumberOfInputMethodChangesRecently значение 0
260       Возвращает false
263   Если (HadAnyChangeOfInputMethodInTheLastThrashingWindow())
265     Операция — NumberOfInputMethodChangesRecently++
266     Если (NumberOfInputMethodChangesRecently > InputSettings.GetInputMethodThrashingLimit())
268       Записывает в LastTimeInputMethodThrashingBegan значение Now
270       Вызывает AddOrRemoveInputTypeLock(TEXT("InputMethodThrashing"), ECommonInputType::MouseAndKeyboard, true)
271       Записывает в NumberOfInputMethodChangesRecently значение 0
272       Возвращает true
275   Иначе
277     Записывает в NumberOfInputMethodChangesRecently значение 0
280 Возвращает false
```

<a id="sym-598426"></a>

## UCommonInputSubsystem::RecalculateCurrentInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 283 · function

```
void UCommonInputSubsystem::RecalculateCurrentInputType()
```

AST · строки 283–336

```
285 Объявляет — ECommonInputType LockedInput = LockInput(RawInputType);
287 Если (LockedInput != CurrentInputType)
289   Ветка препроцессора — #if !UE_BUILD_SHIPPING
290     Если (bDumpInputTypeChangeCallstack)
292       Объявляет — const uint32 DumpCallstackSize = 65535;
293       Объявляет — ANSICHAR DumpCallstack[DumpCallstackSize] = { 0 };
294       Объявляет — FString ScriptStack = FFrame::GetScriptCallstack(true /* bReturnEmpty */);
295       Вызывает FPlatformStackWalk::StackWalkAndDump(DumpCallstack, DumpCallstackSize, 0)
296       Вызывает UE_LOGF(LogCommonInput, Log, "--- Input Changing Callstack ---")
297       Вызывает UE_LOGF(LogCommonInput, Log, "Script Stack:\n%ls", *ScriptStack)
298       Вызывает UE_LOGF(LogCommonInput, Log, "Callstack:\n%ls", ANSI_TO_TCHAR(DumpCallstack))
302   Записывает в CurrentInputType значение LockedInput
304   Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
305   Объявляет — ULocalPlayer* LocalPlayer = GetLocalPlayerChecked();
306   Объявляет — bool bCursorUser = LocalPlayer && LocalPlayer->GetSlateUser() == SlateApplication.GetCursorUser();
308   Выбор ветви — switch (CurrentInputType)
310     Ветка ECommonInputType::Gamepad
311       Вызывает UE_LOGF(LogCommonInput, Log, "UCommonInputSubsystem::RecalculateCurrentInputType(): Using Gamepad")
312       Если (bCursorUser)
314         Вызывает SlateApplication.UsePlatformCursorForCursorUser(bEnableGamepadPlatformCursor)
316       Вызывает SlateApplication.SetGameAllowsFakingTouchEvents(false)
317       Выходит из ближайшего цикла или switch — break;
318     Ветка ECommonInputType::Touch
319       Вызывает UE_LOGF(LogCommonInput, Log, "UCommonInputSubsystem::RecalculateCurrentInputType(): Using Touch")
320       Вызывает SlateApplication.SetGameAllowsFakingTouchEvents(true)
321       Вызывает SlateApplication.SetGameIsFakingTouchEvents(LocalPlayer && LocalPlayer->ViewportClient && LocalPlayer->ViewportClient->GetUseMouseForTouch())
322       Выходит из ближайшего цикла или switch — break;
323     Ветка ECommonInputType::MouseAndKeyboard
324     Ветка default
325       Вызывает UE_LOGF(LogCommonInput, Log, "UCommonInputSubsystem::RecalculateCurrentInputType(): Using Mouse")
326       Если (bCursorUser)
328         Вызывает SlateApplication.UsePlatformCursorForCursorUser(true)
330       Вызывает SlateApplication.SetGameAllowsFakingTouchEvents(false)
331       Выходит из ближайшего цикла или switch — break;
334   Вызывает BroadcastInputMethodChanged()
```

<a id="sym-598427"></a>

## UCommonInputSubsystem::HandleOnVirtualKeyboardShown

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 338 · function

```
void UCommonInputSubsystem::HandleOnVirtualKeyboardShown(FPlatformRect VkRect)
```

AST · строки 338–344

```
340 Если (FPlatformMisc::IsDeviceGamingHandheld() && CurrentInputType == ECommonInputType::Gamepad)
342   Вызывает AddOrRemoveInputTypeLock(TEXT("HandheldVirtualKeyboard"), ECommonInputType::Gamepad, true)
```

<a id="sym-598428"></a>

## UCommonInputSubsystem::HandleOnVirtualKeyboardHidden

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 346 · function

```
void UCommonInputSubsystem::HandleOnVirtualKeyboardHidden()
```

AST · строки 346–352

```
348 Если (FPlatformMisc::IsDeviceGamingHandheld())
350   Вызывает AddOrRemoveInputTypeLock(TEXT("HandheldVirtualKeyboard"), ECommonInputType::Gamepad, false)
```

<a id="sym-598429"></a>

## UCommonInputSubsystem::SetCurrentInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 354 · function

```
void UCommonInputSubsystem::SetCurrentInputType(ECommonInputType NewInputType)
```

AST · строки 354–366

```
356 Если (((RawInputType != NewInputType) || bInputMethodLockedByThrashing) && PlatformSupportsInputType(NewInputType))
358   Записывает в RawInputType значение NewInputType
360   Записывает в bInputMethodLockedByThrashing значение CheckForInputMethodThrashing(NewInputType)
361   Если (!bInputMethodLockedByThrashing)
363     Вызывает RecalculateCurrentInputType()
```

<a id="sym-598430"></a>

## UCommonInputSubsystem::GetCurrentGamepadName

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 368 · function

```
const FName UCommonInputSubsystem::GetCurrentGamepadName() const
```

AST · строки 368–371

```
370 Возвращает GamepadInputType
```

<a id="sym-598431"></a>

## UCommonInputSubsystem::SetGamepadInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 373 · function

```
void UCommonInputSubsystem::SetGamepadInputType(const FName InGamepadInputType)
```

AST · строки 373–383

```
375 Если (ensure(UCommonInputPlatformSettings::Get()->CanChangeGamepadType()))
377   Записывает в GamepadInputType значение InGamepadInputType
381   Вызывает BroadcastInputMethodChanged()
```

<a id="sym-598432"></a>

## UCommonInputSubsystem::IsUsingPointerInput

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 385 · function

```
bool UCommonInputSubsystem::IsUsingPointerInput() const
```

AST · строки 385–407

```
387 Объявляет — bool bUsingPointerInput = false;
389 Выбор ветви — switch (RawInputType)
391   Ветка ECommonInputType::MouseAndKeyboard
392   Ветка ECommonInputType::Touch
394     Записывает в bUsingPointerInput значение true
396     Выходит из ближайшего цикла или switch — break;
398   Ветка ECommonInputType::Gamepad
399   Ветка default
401     Записывает в bUsingPointerInput значение false
403     Выходит из ближайшего цикла или switch — break;
406 Возвращает bUsingPointerInput
```

<a id="sym-598433"></a>

## UCommonInputSubsystem::ShouldShowInputKeys

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 409 · function

```
bool UCommonInputSubsystem::ShouldShowInputKeys() const
```

Результат определяет оператор != для левого операнда GCommonInputKeysVisible и правого операнда 0.

AST · строки 409–412

```
411 Возвращает GCommonInputKeysVisible != 0
```

<a id="sym-598434"></a>

## UCommonInputSubsystem::Tick

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 414 · function

```
bool UCommonInputSubsystem::Tick(float DeltaTime)
```

AST · строки 414–419

```
416 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UCommonInputSubsystem_Tick)
418 Возвращает true
```

<a id="sym-598435"></a>

## UCommonInputSubsystem::ShouldShowInputKeysChanged

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 421 · function

```
void UCommonInputSubsystem::ShouldShowInputKeysChanged(IConsoleVariable * Var)
```

Передаёт управление BroadcastInputMethodChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 421–425

```
424 Вызывает BroadcastInputMethodChanged()
```

<a id="sym-598436"></a>

## UCommonInputSubsystem::PlatformSupportsHardwareCursor

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 427 · function

```
bool UCommonInputSubsystem::PlatformSupportsHardwareCursor() const
```

AST · строки 427–434

```
429 Ветка препроцессора — #if PLATFORM_DESKTOP
430   Возвращает true
431   Ветка препроцессора — #else
432     Возвращает false
```

<a id="sym-598437"></a>

## UCommonInputSubsystem::SetCursorPosition

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 436 · function

```
void UCommonInputSubsystem::SetCursorPosition(FVector2D NewPosition,bool bForce)
```

AST · строки 436–448

```
438 Если (CommonInputPreprocessor)
440   Записывает в CommonInputPreprocessor->bIgnoreNextMove значение true
443 Объявляет — ULocalPlayer* LocalPlayer = GetLocalPlayerChecked();
444 Если (TSharedPtr<FSlateUser> SlateUser = LocalPlayer ? LocalPlayer->GetSlateUser() : nullptr)
446   Вызывает UpdateCursorPosition(SlateUser.ToSharedRef(), NewPosition, bForce)
```

<a id="sym-598438"></a>

## UCommonInputSubsystem::UpdateCursorPosition

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 450 · function

```
void UCommonInputSubsystem::UpdateCursorPosition(TSharedRef<FSlateUser> SlateUser,const FVector2D & NewPosition,bool bForce)
```

AST · строки 450–486

```
452 Объявляет — const FVector2D ClampedNewPosition = ClampPositionToViewport(NewPosition);
455 Объявляет — const FVector2D OldPosition = SlateUser->GetCursorPosition();
458 Объявляет — int32 NewIntPosX = ClampedNewPosition.X;
459 Объявляет — int32 NewIntPosY = ClampedNewPosition.Y;
460 Объявляет — int32 OldIntPosX = OldPosition.X;
461 Объявляет — int32 OldIntPosY = OldPosition.Y;
462 Если (bForce || OldIntPosX != NewIntPosX || OldIntPosY != NewIntPosY)
465   Вызывает SlateUser->SetCursorPosition(NewIntPosX, NewIntPosY)
468   Объявляет — const FVector2D UpdatedPosition = SlateUser->GetCursorPosition();
470   Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
473   Объявляет — FPointerEvent MouseEvent( FSlateApplicationBase::CursorPointerIndex, UpdatedPosition, OldPosition, SlateApp.GetPressedMouseButtons(), EKeys::Invalid, 0, SlateApp.GetPlatformApplication()->GetModifierKeys() );
484   Вызывает SlateApp.ProcessMouseMoveEvent(MouseEvent)
```

<a id="sym-598439"></a>

## UCommonInputSubsystem::GetIsGamepadSimulatedClick

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 488 · function

```
bool UCommonInputSubsystem::GetIsGamepadSimulatedClick() const
```

AST · строки 488–491

```
490 Возвращает bIsGamepadSimulatedClick
```

<a id="sym-598440"></a>

## UCommonInputSubsystem::SetIsGamepadSimulatedClick

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 493 · function

```
void UCommonInputSubsystem::SetIsGamepadSimulatedClick(bool bNewIsGamepadSimulatedClick)
```

AST · строки 493–500

```
495 Если (bIsGamepadSimulatedClick != bNewIsGamepadSimulatedClick)
497   Записывает в bIsGamepadSimulatedClick значение bNewIsGamepadSimulatedClick
498   Вызывает UE_CLOGF(bIsGamepadSimulatedClick, LogCommonInput, VeryVerbose, "UCommonInputSubsystem::SetIsGamepadSimulatedClick(): Click is being simulated")
```

<a id="sym-598441"></a>

## UCommonInputSubsystem::ClampPositionToViewport

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 502 · function

```
FVector2D UCommonInputSubsystem::ClampPositionToViewport(const FVector2D & InPosition) const
```

AST · строки 502–528

```
504 Объявляет — UWorld* World = GetWorld();
505 Если (!World || !World->IsGameWorld())
507   Возвращает InPosition
510 Объявляет — UGameViewportClient* GameViewport = World->GetGameViewport();
511 Если (!GameViewport || !GameViewport->Viewport || !GameViewport->GetWindow().IsValid())
513   Возвращает InPosition
516 Объявляет — TSharedPtr<SViewport> GameViewportWidget = GameViewport->GetGameViewportWidget();
517 Если (GameViewportWidget.IsValid())
519   Объявляет — const FGeometry& ViewportGeometry = GameViewportWidget->GetCachedGeometry();
520   Объявляет — FVector2D LocalPosition = ViewportGeometry.AbsoluteToLocal(InPosition);
521   Записывает в LocalPosition.X значение FMath::Clamp(LocalPosition.X, 1.0f, ViewportGeometry.GetLocalSize().X - 1.0f)
522   Записывает в LocalPosition.Y значение FMath::Clamp(LocalPosition.Y, 1.0f, ViewportGeometry.GetLocalSize().Y - 1.0f)
524   Возвращает ViewportGeometry.LocalToAbsolute(LocalPosition)
527 Возвращает InPosition
```

<a id="sym-598442"></a>

## UCommonInputSubsystem::PlatformSupportsInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 530 · function

```
bool UCommonInputSubsystem::PlatformSupportsInputType(ECommonInputType InInputType) const
```

AST · строки 530–571

```
532 Объявляет — bool bPlatformSupportsInput = UCommonInputPlatformSettings::Get()->SupportsInputType(InInputType);
533 Выбор ветви — switch (InInputType)
535   Ветка ECommonInputType::MouseAndKeyboard
537     Ветка препроцессора — #if UE_COMMONINPUT_PLATFORM_KBM_REQUIRES_ATTACHED_MOUSE
538       Обновляет bPlatformSupportsInput операцией &= с FSlateApplication::Get().IsMouseAttached()
541     Выходит из ближайшего цикла или switch — break;
542   Ветка ECommonInputType::Touch
544     Обновляет bPlatformSupportsInput операцией &= с !UE_COMMONINPUT_FORCE_TOUCH_SUPPORT_DISABLED
545     Ветка препроцессора — #if !UE_BUILD_SHIPPING
547       Записывает в bPlatformSupportsInput значение true
550     Выходит из ближайшего цикла или switch — break;
551   Ветка ECommonInputType::Gamepad
552   Ветка препроцессора — #if PLATFORM_IOS
554     Объявляет — bool bAllowControllers = false;
555     Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bAllowControllers"), bAllowControllers, GEngineIni)
556     Обновляет bPlatformSupportsInput операцией &= с bAllowControllers
558     Ветка препроцессора — #elif PLATFORM_ANDROID
560       Объявляет — bool bAllowControllers = false;
561       Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bAllowControllers"), bAllowControllers, GEngineIni)
562       Обновляет bPlatformSupportsInput операцией &= с bAllowControllers
565   Выходит из ближайшего цикла или switch — break;
568 Вызывает GetOnPlatformInputSupportOverride().Broadcast(GetLocalPlayer(), InInputType, bPlatformSupportsInput)
570 Возвращает bPlatformSupportsInput
```

<a id="sym-598443"></a>

## UCommonInputSubsystem::IsMobileGamepadKey

Plugins/Runtime/CommonUI/Source/CommonInput/Private/CommonInputSubsystem.cpp, строка 573 · function

```
bool UCommonInputSubsystem::IsMobileGamepadKey(const FKey & InKey)
```

AST · строки 573–584

```
576 Объявляет — static TArray<FKey> PhysicalMobileKeys = { EKeys::Android_Back, EKeys::Android_Menu, EKeys::Android_Volume_Down, EKeys::Android_Volume_Up };
583 Возвращает PhysicalMobileKeys.Contains(InKey)
```

<a id="sym-598444"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputActionDomain.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUIActionDomain,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-598445"></a>

## ICommonInputActionDomainMetaData::SLATE_METADATA_TYPE

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputActionDomain.h, строка 29 · prototype

```
ICommonInputActionDomainMetaData::SLATE_METADATA_TYPE(ICommonInputActionDomainMetaData,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-598446"></a>

## ICommonInputActionDomainMetaData::ICommonInputActionDomainMetaData

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputActionDomain.h, строка 31 · function

```
ICommonInputActionDomainMetaData::ICommonInputActionDomainMetaData(const TWeakObjectPtr<UCommonInputActionDomain> InActionDomain)
```

AST · строки 31–33

```
32 Инициализирует — : ActionDomain(InActionDomain)
33 Пустое тело функции.
```

<a id="sym-598447"></a>

## UCommonInputActionDomain::ShouldBreakInnerEventFlow

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputActionDomain.h, строка 67 · prototype

```
UE_API bool UCommonInputActionDomain::ShouldBreakInnerEventFlow(bool bInputEventHandled) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598328)

<a id="sym-598448"></a>

## UCommonInputActionDomain::ShouldBreakEventFlow

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputActionDomain.h, строка 69 · prototype

```
UE_API bool UCommonInputActionDomain::ShouldBreakEventFlow(bool bDomainHadActiveRoots,bool bInputEventHandledAtLeastOnce) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598329)

<a id="sym-598449"></a>

## FCommonInputKeyBrushConfiguration::FCommonInputKeyBrushConfiguration

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 41 · prototype

```
UE_API FCommonInputKeyBrushConfiguration::FCommonInputKeyBrushConfiguration()
```

[Разбор связанной реализации](symbols-0599.md#sym-598330)

<a id="sym-598450"></a>

## FCommonInputKeyBrushConfiguration::GetInputBrush

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 43 · function

```
const FSlateBrush & FCommonInputKeyBrushConfiguration::GetInputBrush() const
```

Границы Ctags · строки 43–43

```
43 Возвращает KeyBrush
```

<a id="sym-598451"></a>

## FCommonInputKeySetBrushConfiguration::FCommonInputKeySetBrushConfiguration

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 59 · prototype

```
UE_API FCommonInputKeySetBrushConfiguration::FCommonInputKeySetBrushConfiguration()
```

[Разбор связанной реализации](symbols-0599.md#sym-598331)

<a id="sym-598452"></a>

## FCommonInputKeySetBrushConfiguration::GetInputBrush

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 61 · function

```
const FSlateBrush & FCommonInputKeySetBrushConfiguration::GetInputBrush() const
```

Границы Ctags · строки 61–61

```
61 Возвращает KeyBrush
```

<a id="sym-598453"></a>

## CommonUIUtils::TryGetInputBrushFromDataMap

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 97 · prototype

```
bool CommonUIUtils::TryGetInputBrushFromDataMap(FSlateBrush & OutBrush,const FKey & InKey,const TArray<FCommonInputKeyBrushConfiguration> & InInputBrushDataMap)
```

[Разбор связанной реализации](symbols-0599.md#sym-598332)

<a id="sym-598454"></a>

## CommonUIUtils::TryGetInputBrushFromKeySets

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 98 · prototype

```
bool CommonUIUtils::TryGetInputBrushFromKeySets(FSlateBrush & OutBrush,const TArray<FKey> & InKeys,const TArray<FCommonInputKeySetBrushConfiguration> & InInputBrushKeySets)
```

[Разбор связанной реализации](symbols-0599.md#sym-598334)

<a id="sym-598455"></a>

## UCommonUIInputData::NeedsLoadForServer

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 108 · prototype

```
UE_API bool UCommonUIInputData::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598337)

<a id="sym-598456"></a>

## UCommonUIHoldData::UCommonUIHoldData

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 137 · function

```
UCommonUIHoldData::UCommonUIHoldData()
```

AST · строки 137–145

```
139 Записывает в KeyboardAndMouse.HoldTime значение 0.75f
140 Записывает в KeyboardAndMouse.HoldRollbackTime значение 0.0f
141 Записывает в Gamepad.HoldTime значение 0.75f
142 Записывает в Gamepad.HoldRollbackTime значение 0.0f
143 Записывает в Touch.HoldTime значение 0.75f
144 Записывает в Touch.HoldRollbackTime значение 0.0f
```

<a id="sym-598457"></a>

## UCommonInputBaseControllerData::NeedsLoadForServer

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 162 · prototype

```
UE_API bool UCommonInputBaseControllerData::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598338)

<a id="sym-598458"></a>

## UCommonInputBaseControllerData::TryGetInputBrush

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 163 · prototype

```
UE_API bool UCommonInputBaseControllerData::TryGetInputBrush(FSlateBrush & OutBrush,const FKey & Key) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598339)

<a id="sym-598459"></a>

## UCommonInputBaseControllerData::TryGetInputBrush

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 164 · prototype

```
UE_API bool UCommonInputBaseControllerData::TryGetInputBrush(FSlateBrush & OutBrush,const TArray<FKey> & Keys) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598340)

<a id="sym-598460"></a>

## UCommonInputBaseControllerData::PreSave

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 166 · prototype

```
UE_API void UCommonInputBaseControllerData::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0599.md#sym-598341)

<a id="sym-598461"></a>

## UCommonInputBaseControllerData::PostLoad

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 167 · prototype

```
UE_API void UCommonInputBaseControllerData::PostLoad()
```

[Разбор связанной реализации](symbols-0599.md#sym-598344)

<a id="sym-598462"></a>

## UCommonInputBaseControllerData::GetRegisteredGamepads

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 207 · prototype

```
UE_API const TArray<FName> & UCommonInputBaseControllerData::GetRegisteredGamepads()
```

[Разбор связанной реализации](symbols-0599.md#sym-598345)

<a id="sym-598463"></a>

## UCommonInputBaseControllerData::PostEditChangeProperty

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 211 · prototype

```
UE_API void UCommonInputBaseControllerData::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598347)

<a id="sym-598464"></a>

## UCommonInputPlatformSettings::UCommonInputPlatformSettings

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 223 · prototype

```
UE_API UCommonInputPlatformSettings::UCommonInputPlatformSettings()
```

[Разбор связанной реализации](symbols-0599.md#sym-598348)

<a id="sym-598465"></a>

## UCommonInputPlatformSettings::PostLoad

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 225 · prototype

```
UE_API void UCommonInputPlatformSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0599.md#sym-598349)

<a id="sym-598466"></a>

## UCommonInputPlatformSettings::Get

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 227 · function

```
UCommonInputPlatformSettings * UCommonInputPlatformSettings::Get()
```

AST · строки 227–230

```
229 Возвращает UPlatformSettingsManager::Get().GetSettingsForPlatform<UCommonInputPlatformSettings>()
```

<a id="sym-598467"></a>

## UCommonInputPlatformSettings::TryGetInputBrush

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 232 · prototype

```
UE_API bool UCommonInputPlatformSettings::TryGetInputBrush(FSlateBrush & OutBrush,FKey Key,ECommonInputType InputType,const FName GamepadName) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598352)

<a id="sym-598468"></a>

## UCommonInputPlatformSettings::TryGetInputBrush

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 233 · prototype

```
UE_API bool UCommonInputPlatformSettings::TryGetInputBrush(FSlateBrush & OutBrush,const TArray<FKey> & Keys,ECommonInputType InputType,const FName GamepadName) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598353)

<a id="sym-598469"></a>

## UCommonInputPlatformSettings::GetControllerData

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 235 · function

```
TArray<TSoftClassPtr<UCommonInputBaseControllerData>> UCommonInputPlatformSettings::GetControllerData() const
```

AST · строки 235–238

```
237 Возвращает ControllerData
```

<a id="sym-598470"></a>

## UCommonInputPlatformSettings::GetControllerDataForInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 239 · prototype

```
UE_API TArray<const UCommonInputBaseControllerData * > UCommonInputPlatformSettings::GetControllerDataForInputType(ECommonInputType InputType,const FName GamepadName) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598354)

<a id="sym-598471"></a>

## UCommonInputPlatformSettings::AddControllerDataEntry

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 240 · prototype

```
UE_API void UCommonInputPlatformSettings::AddControllerDataEntry(TSoftClassPtr<UCommonInputBaseControllerData> Entry)
```

[Разбор связанной реализации](symbols-0599.md#sym-598355)

<a id="sym-598472"></a>

## UCommonInputPlatformSettings::RemoveControllerDataEntry

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 241 · prototype

```
UE_API void UCommonInputPlatformSettings::RemoveControllerDataEntry(TSoftClassPtr<UCommonInputBaseControllerData> Entry)
```

[Разбор связанной реализации](symbols-0599.md#sym-598356)

<a id="sym-598473"></a>

## UCommonInputPlatformSettings::GetBestGamepadNameForHardware

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 243 · prototype

```
UE_API FName UCommonInputPlatformSettings::GetBestGamepadNameForHardware(FName CurrentGamepadName,FName InputDeviceName,const FString & HardwareDeviceIdentifier)
```

[Разбор связанной реализации](symbols-0599.md#sym-598359)

<a id="sym-598474"></a>

## UCommonInputPlatformSettings::GetDefaultInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 245 · function

```
ECommonInputType UCommonInputPlatformSettings::GetDefaultInputType() const
```

AST · строки 245–248

```
247 Возвращает DefaultInputType
```

<a id="sym-598475"></a>

## UCommonInputPlatformSettings::SupportsInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 250 · prototype

```
UE_API bool UCommonInputPlatformSettings::SupportsInputType(ECommonInputType InputType) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598360)

<a id="sym-598476"></a>

## UCommonInputPlatformSettings::GetDefaultGamepadName

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 252 · function

```
const FName UCommonInputPlatformSettings::GetDefaultGamepadName() const
```

AST · строки 252–255

```
254 Возвращает DefaultGamepadName
```

<a id="sym-598477"></a>

## UCommonInputPlatformSettings::CanChangeGamepadType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 257 · function

```
bool UCommonInputPlatformSettings::CanChangeGamepadType() const
```

AST · строки 257–260

```
259 Возвращает bCanChangeGamepadType
```

<a id="sym-598478"></a>

## UCommonInputPlatformSettings::PostEditChangeProperty

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 263 · prototype

```
UE_API void UCommonInputPlatformSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598361)

<a id="sym-598479"></a>

## UCommonInputPlatformSettings::PostReloadConfig

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 265 · prototype

```
UE_API void UCommonInputPlatformSettings::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-0599.md#sym-598362)

<a id="sym-598480"></a>

## UCommonInputPlatformSettings::InitializeControllerData

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 268 · prototype

```
UE_API void UCommonInputPlatformSettings::InitializeControllerData() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598350)

<a id="sym-598481"></a>

## UCommonInputPlatformSettings::InitializePlatformDefaults

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 269 · prototype

```
UE_API void UCommonInputPlatformSettings::InitializePlatformDefaults()
```

[Разбор связанной реализации](symbols-0599.md#sym-598351)

<a id="sym-598482"></a>

## FCommonInputPlatformBaseData::FCommonInputPlatformBaseData

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 305 · function

```
FCommonInputPlatformBaseData::FCommonInputPlatformBaseData()
```

AST · строки 305–313

```
307 Записывает в DefaultInputType значение ECommonInputType::Gamepad
308 Записывает в bSupportsMouseAndKeyboard значение false
309 Записывает в bSupportsGamepad значение true
310 Записывает в bCanChangeGamepadType значение true
311 Записывает в bSupportsTouch значение false
312 Записывает в DefaultGamepadName значение FCommonInputDefaults::GamepadGeneric
```

<a id="sym-598483"></a>

## FCommonInputPlatformBaseData::~FCommonInputPlatformBaseData

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 314 · prototype

```
FCommonInputPlatformBaseData::~FCommonInputPlatformBaseData()
```

Явное объявление · строки 314–314

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-598484"></a>

## FCommonInputPlatformBaseData::TryGetInputBrush

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 316 · prototype

```
UE_API bool FCommonInputPlatformBaseData::TryGetInputBrush(FSlateBrush & OutBrush,FKey Key,ECommonInputType InputType,const FName & GamepadName) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598363)

<a id="sym-598485"></a>

## FCommonInputPlatformBaseData::TryGetInputBrush

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 317 · prototype

```
UE_API bool FCommonInputPlatformBaseData::TryGetInputBrush(FSlateBrush & OutBrush,const TArray<FKey> & Keys,ECommonInputType InputType,const FName & GamepadName) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598364)

<a id="sym-598486"></a>

## FCommonInputPlatformBaseData::GetDefaultInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 320 · function

```
ECommonInputType FCommonInputPlatformBaseData::GetDefaultInputType() const
```

AST · строки 320–323

```
322 Возвращает DefaultInputType
```

<a id="sym-598487"></a>

## FCommonInputPlatformBaseData::SupportsInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 325 · function

```
bool FCommonInputPlatformBaseData::SupportsInputType(ECommonInputType InputType) const
```

AST · строки 325–346

```
327 Выбор ветви — switch (InputType)
329   Ветка ECommonInputType::MouseAndKeyboard
331     Возвращает bSupportsMouseAndKeyboard
333     Выходит из ближайшего цикла или switch — break;
334   Ветка ECommonInputType::Gamepad
336     Возвращает bSupportsGamepad
338     Выходит из ближайшего цикла или switch — break;
339   Ветка ECommonInputType::Touch
341     Возвращает bSupportsTouch
343     Выходит из ближайшего цикла или switch — break;
345 Возвращает false
```

<a id="sym-598488"></a>

## FCommonInputPlatformBaseData::GetDefaultGamepadName

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 348 · function

```
const FName FCommonInputPlatformBaseData::GetDefaultGamepadName() const
```

AST · строки 348–351

```
350 Возвращает DefaultGamepadName
```

<a id="sym-598489"></a>

## FCommonInputPlatformBaseData::CanChangeGamepadType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 353 · function

```
bool FCommonInputPlatformBaseData::CanChangeGamepadType() const
```

AST · строки 353–356

```
355 Возвращает bCanChangeGamepadType
```

<a id="sym-598490"></a>

## FCommonInputPlatformBaseData::GetControllerData

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 358 · function

```
TArray<TSoftClassPtr<UCommonInputBaseControllerData>> FCommonInputPlatformBaseData::GetControllerData()
```

AST · строки 358–361

```
360 Возвращает ControllerData
```

<a id="sym-598491"></a>

## FCommonInputPlatformBaseData::GetRegisteredPlatforms

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 363 · prototype

```
UE_API const TArray<FName> & FCommonInputPlatformBaseData::GetRegisteredPlatforms()
```

[Разбор связанной реализации](symbols-0599.md#sym-598365)

<a id="sym-598492"></a>

## FCommonInputBase::GetCurrentPlatformName

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 394 · prototype

```
FName FCommonInputBase::GetCurrentPlatformName()
```

[Разбор связанной реализации](symbols-0599.md#sym-598367)

<a id="sym-598493"></a>

## FCommonInputBase::GetInputSettings

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 396 · prototype

```
UCommonInputSettings * FCommonInputBase::GetInputSettings()
```

[Разбор связанной реализации](symbols-0599.md#sym-598368)

<a id="sym-598494"></a>

## FCommonInputBase::GetCurrentPlatformDefaults

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputBaseTypes.h, строка 398 · prototype

```
void FCommonInputBase::GetCurrentPlatformDefaults(ECommonInputType & OutDefaultInputType,FName & OutDefaultGamepadName)
```

[Разбор связанной реализации](symbols-0599.md#sym-598369)

<a id="sym-598495"></a>

## LexToString

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputModeTypes.h, строка 20 · function

```
const TCHAR * LexToString(ECommonInputMode Value)
```

AST · строки 20–29

```
22 Выбор ветви — switch (Value)
24   Ветка ECommonInputMode::Menu
24     Возвращает TEXT("Menu")
24     Выходит из ближайшего цикла или switch — break;
25   Ветка ECommonInputMode::Game
25     Возвращает TEXT("Game")
25     Выходит из ближайшего цикла или switch — break;
26   Ветка ECommonInputMode::All
26     Возвращает TEXT("All")
26     Выходит из ближайшего цикла или switch — break;
28 Возвращает TEXT("Unknown")
```

<a id="sym-598496"></a>

## FCommonInputPreprocessor::FCommonInputPreprocessor

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 21 · prototype

```
UE_API FCommonInputPreprocessor::FCommonInputPreprocessor(UCommonInputSubsystem & InCommonInputSubsystem)
```

[Разбор связанной реализации](symbols-0599.md#sym-598382)

<a id="sym-598497"></a>

## FCommonInputPreprocessor::Tick

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 24 · prototype

```
UE_API void FCommonInputPreprocessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

[Разбор связанной реализации](symbols-0599.md#sym-598383)

Комментарий исходника

```
~ Begin IInputProcessor Interface
```

<a id="sym-598498"></a>

## FCommonInputPreprocessor::HandleKeyDownEvent

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 25 · prototype

```
UE_API bool FCommonInputPreprocessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598384)

<a id="sym-598499"></a>

## FCommonInputPreprocessor::HandleAnalogInputEvent

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 26 · prototype

```
UE_API bool FCommonInputPreprocessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598385)

<a id="sym-598500"></a>

## FCommonInputPreprocessor::HandleMouseMoveEvent

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 27 · prototype

```
UE_API bool FCommonInputPreprocessor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598386)

<a id="sym-598501"></a>

## FCommonInputPreprocessor::HandleMouseButtonDownEvent

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 28 · prototype

```
UE_API bool FCommonInputPreprocessor::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598387)

<a id="sym-598502"></a>

## FCommonInputPreprocessor::HandleMouseButtonDoubleClickEvent

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 29 · prototype

```
UE_API bool FCommonInputPreprocessor::HandleMouseButtonDoubleClickEvent(FSlateApplication & SlateApp,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598388)

<a id="sym-598503"></a>

## FCommonInputPreprocessor::HandleMouseWheelOrGestureEvent

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 30 · prototype

```
UE_API bool FCommonInputPreprocessor::HandleMouseWheelOrGestureEvent(FSlateApplication & SlateApp,const FPointerEvent & InWheelEvent,const FPointerEvent * InGestureEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598389)

<a id="sym-598504"></a>

## FCommonInputPreprocessor::GetDebugName

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 31 · function

```
const TCHAR * FCommonInputPreprocessor::GetDebugName() const
```

Возвращает результат TEXT с аргументами "CommonInput". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("CommonInput")
```

<a id="sym-598505"></a>

## FCommonInputPreprocessor::SetInputTypeFilter

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 34 · prototype

```
UE_API void FCommonInputPreprocessor::SetInputTypeFilter(ECommonInputType InputType,FName InReason,bool InFilter)
```

[Разбор связанной реализации](symbols-0599.md#sym-598390)

<a id="sym-598506"></a>

## FCommonInputPreprocessor::IsInputMethodBlocked

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 36 · prototype

```
UE_API bool FCommonInputPreprocessor::IsInputMethodBlocked(ECommonInputType InputType) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598391)

<a id="sym-598507"></a>

## FCommonInputPreprocessor::IsRelevantInput

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 41 · prototype

```
UE_API bool FCommonInputPreprocessor::IsRelevantInput(FSlateApplication & SlateApp,const FInputEvent & InputEvent,const ECommonInputType DesiredInputType)
```

[Разбор связанной реализации](symbols-0599.md#sym-598392)

<a id="sym-598508"></a>

## FCommonInputPreprocessor::RefreshCurrentInputMethod

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 43 · prototype

```
UE_API void FCommonInputPreprocessor::RefreshCurrentInputMethod(ECommonInputType InputMethod)
```

[Разбор связанной реализации](symbols-0599.md#sym-598393)

<a id="sym-598509"></a>

## FCommonInputPreprocessor::GetInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 45 · prototype

```
UE_API ECommonInputType FCommonInputPreprocessor::GetInputType(const FKey & Key)
```

[Разбор связанной реализации](symbols-0599.md#sym-598394)

<a id="sym-598510"></a>

## FCommonInputPreprocessor::GetInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputPreprocessor.h, строка 47 · prototype

```
UE_API ECommonInputType FCommonInputPreprocessor::GetInputType(const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598395)

<a id="sym-598511"></a>

## UCommonInputSettings::UCommonInputSettings

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 30 · prototype

```
UE_API UCommonInputSettings::UCommonInputSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0599.md#sym-598397)

<a id="sym-598512"></a>

## UCommonInputSettings::LoadData

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 33 · prototype

```
UE_API void UCommonInputSettings::LoadData()
```

[Разбор связанной реализации](symbols-0599.md#sym-598398)

Комментарий исходника

```
Called to load CommonUISetting data, if bAutoLoadData if set to false then game code must call LoadData().
```

<a id="sym-598513"></a>

## UCommonInputSettings::PostEditChangeProperty

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 36 · prototype

```
UE_API void UCommonInputSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598399)

<a id="sym-598514"></a>

## UCommonInputSettings::ValidateData

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 40 · prototype

```
UE_API void UCommonInputSettings::ValidateData()
```

[Разбор связанной реализации](symbols-0599.md#sym-598402)

Комментарий исходника

```
Called to check that the data we have previously attempted to load is actually loaded and will attempt to load if it is not.
```

<a id="sym-598515"></a>

## UCommonInputSettings::GetDefaultClickAction

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 42 · prototype

```
UE_API FDataTableRowHandle UCommonInputSettings::GetDefaultClickAction() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598403)

<a id="sym-598516"></a>

## UCommonInputSettings::GetDefaultBackAction

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 43 · prototype

```
UE_API FDataTableRowHandle UCommonInputSettings::GetDefaultBackAction() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598404)

<a id="sym-598517"></a>

## UCommonInputSettings::GetDefaultHoldData

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 46 · prototype

```
UE_API TSubclassOf<UCommonUIHoldData> UCommonInputSettings::GetDefaultHoldData() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598405)

Комментарий исходника

```
Default Hold Data
```

<a id="sym-598518"></a>

## UCommonInputSettings::GetEnhancedInputClickAction

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 48 · prototype

```
UE_API UInputAction * UCommonInputSettings::GetEnhancedInputClickAction() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598406)

<a id="sym-598519"></a>

## UCommonInputSettings::GetEnhancedInputBackAction

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 49 · prototype

```
UE_API UInputAction * UCommonInputSettings::GetEnhancedInputBackAction() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598407)

<a id="sym-598520"></a>

## UCommonInputSettings::GetEnableInputMethodThrashingProtection

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 51 · function

```
bool UCommonInputSettings::GetEnableInputMethodThrashingProtection() const
```

AST · строки 51–51

```
51 Возвращает bEnableInputMethodThrashingProtection
```

<a id="sym-598521"></a>

## UCommonInputSettings::GetInputMethodThrashingLimit

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 53 · function

```
int32 UCommonInputSettings::GetInputMethodThrashingLimit() const
```

AST · строки 53–53

```
53 Возвращает InputMethodThrashingLimit
```

<a id="sym-598522"></a>

## UCommonInputSettings::GetInputMethodThrashingWindowInSeconds

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 55 · function

```
double UCommonInputSettings::GetInputMethodThrashingWindowInSeconds() const
```

AST · строки 55–55

```
55 Возвращает InputMethodThrashingWindowInSeconds
```

<a id="sym-598523"></a>

## UCommonInputSettings::GetInputMethodThrashingCooldownInSeconds

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 57 · function

```
double UCommonInputSettings::GetInputMethodThrashingCooldownInSeconds() const
```

AST · строки 57–57

```
57 Возвращает InputMethodThrashingCooldownInSeconds
```

<a id="sym-598524"></a>

## UCommonInputSettings::GetAllowOutOfFocusDeviceInput

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 59 · function

```
bool UCommonInputSettings::GetAllowOutOfFocusDeviceInput() const
```

AST · строки 59–59

```
59 Возвращает bAllowOutOfFocusDeviceInput
```

<a id="sym-598525"></a>

## UCommonInputSettings::GetEnableDefaultInputConfig

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 61 · function

```
bool UCommonInputSettings::GetEnableDefaultInputConfig() const
```

AST · строки 61–61

```
61 Возвращает bEnableDefaultInputConfig
```

<a id="sym-598526"></a>

## UCommonInputSettings::GetEnableEnhancedInputSupport

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 63 · function

```
bool UCommonInputSettings::GetEnableEnhancedInputSupport() const
```

AST · строки 63–63

```
63 Возвращает bEnableEnhancedInputSupport
```

<a id="sym-598527"></a>

## UCommonInputSettings::GetEnableAutomaticGamepadTypeDetection

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 65 · function

```
bool UCommonInputSettings::GetEnableAutomaticGamepadTypeDetection() const
```

AST · строки 65–65

```
65 Возвращает bEnableAutomaticGamepadTypeDetection
```

<a id="sym-598528"></a>

## UCommonInputSettings::GetActionDomainTable

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 67 · function

```
TObjectPtr<UCommonInputActionDomainTable> UCommonInputSettings::GetActionDomainTable() const
```

AST · строки 67–67

```
67 Возвращает ActionDomainTablePtr
```

<a id="sym-598529"></a>

## UCommonInputSettings::GetPlatformNameUpgradeMap

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 69 · function

```
const TMap<FName,FName> & UCommonInputSettings::GetPlatformNameUpgradeMap() const
```

Границы Ctags · строки 69–69

```
69 Возвращает PlatformNameUpgrades
```

<a id="sym-598530"></a>

## UCommonInputSettings::IsEnhancedInputSupportEnabled

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 75 · prototype

```
UE_API bool UCommonInputSettings::IsEnhancedInputSupportEnabled()
```

[Разбор связанной реализации](symbols-0599.md#sym-598408)

Комментарий исходника

```
Static version of enhanced input support check, exists to hide based on edit condition
```

<a id="sym-598531"></a>

## UCommonInputSettings::PostInitProperties

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 78 · prototype

```
UE_API void UCommonInputSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0599.md#sym-598409)

<a id="sym-598532"></a>

## UCommonInputSettings::LoadInputData

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 136 · prototype

```
UE_API void UCommonInputSettings::LoadInputData()
```

[Разбор связанной реализации](symbols-0599.md#sym-598400)

<a id="sym-598533"></a>

## UCommonInputSettings::LoadActionDomainTable

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSettings.h, строка 137 · prototype

```
UE_API void UCommonInputSettings::LoadActionDomainTable()
```

[Разбор связанной реализации](symbols-0599.md#sym-598401)

<a id="sym-598534"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 20 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FInputMethodChangedDelegate,ECommonInputType,bNewInputType)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FInputMethodChangedDelegate,ECommonInputType,bNewInputType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-598535"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FPlatformInputSupportOverrideDelegate,ULocalPlayer *,ECommonInputType,bool &)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlatformInputSupportOverrideDelegate,ULocalPlayer *,ECommonInputType,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-598536"></a>

## DECLARE_EVENT_OneParam

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 22 · prototype

```
DECLARE_EVENT_OneParam(FCommonInputPreprocessor,FGamepadChangeDetectedEvent,FName)
```

Явное объявление · строки 22–22

```
Объявляет событие. Аргументы объявления — (FCommonInputPreprocessor,FGamepadChangeDetectedEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-598537"></a>

## UCommonInputSubsystem::Get

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 30 · prototype

```
UE_API UCommonInputSubsystem * UCommonInputSubsystem::Get(const ULocalPlayer * LocalPlayer)
```

[Разбор связанной реализации](symbols-0599.md#sym-598410)

<a id="sym-598538"></a>

## UCommonInputSubsystem::UCommonInputSubsystem

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 32 · prototype

```
UE_API UCommonInputSubsystem::UCommonInputSubsystem()
```

[Разбор связанной реализации](symbols-0599.md#sym-598411)

<a id="sym-598539"></a>

## UCommonInputSubsystem::Initialize

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 34 · prototype

```
UE_API void UCommonInputSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0599.md#sym-598412)

<a id="sym-598540"></a>

## UCommonInputSubsystem::Deinitialize

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 35 · prototype

```
UE_API void UCommonInputSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0599.md#sym-598413)

<a id="sym-598541"></a>

## UCommonInputSubsystem::DECLARE_EVENT_OneParam

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 37 · prototype

```
UCommonInputSubsystem::DECLARE_EVENT_OneParam(UCommonInputSubsystem,FInputMethodChangedEvent,ECommonInputType)
```

Явное объявление · строки 37–37

```
Объявляет событие. Аргументы объявления — (UCommonInputSubsystem,FInputMethodChangedEvent,ECommonInputType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-598542"></a>

## UCommonInputSubsystem::GetOnGamepadChangeDetected

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 40 · prototype

```
UE_API FGamepadChangeDetectedEvent & UCommonInputSubsystem::GetOnGamepadChangeDetected()
```

[Разбор связанной реализации](symbols-0599.md#sym-598414)

<a id="sym-598543"></a>

## UCommonInputSubsystem::SetInputTypeFilter

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 42 · prototype

```
UE_API void UCommonInputSubsystem::SetInputTypeFilter(ECommonInputType InputType,FName Reason,bool Filter)
```

[Разбор связанной реализации](symbols-0599.md#sym-598415)

<a id="sym-598544"></a>

## UCommonInputSubsystem::GetInputTypeFilter

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 43 · prototype

```
UE_API bool UCommonInputSubsystem::GetInputTypeFilter(ECommonInputType InputType) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598416)

<a id="sym-598545"></a>

## UCommonInputSubsystem::AddOrRemoveInputTypeLock

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 46 · prototype

```
UE_API void UCommonInputSubsystem::AddOrRemoveInputTypeLock(FName InReason,ECommonInputType InInputType,bool bAddLock)
```

[Разбор связанной реализации](symbols-0599.md#sym-598417)

<a id="sym-598546"></a>

## UCommonInputSubsystem::IsInputMethodActive

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 49 · prototype

```
UE_API bool UCommonInputSubsystem::IsInputMethodActive(ECommonInputType InputMethod) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598418)

<a id="sym-598547"></a>

## UCommonInputSubsystem::GetCurrentInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 53 · prototype

```
UE_API ECommonInputType UCommonInputSubsystem::GetCurrentInputType() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598422)

Комментарий исходника

```
The current input type based on the last input received on the device.
```

<a id="sym-598548"></a>

## UCommonInputSubsystem::GetDefaultInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 57 · prototype

```
UE_API ECommonInputType UCommonInputSubsystem::GetDefaultInputType() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598423)

Комментарий исходника

```
The default input type for the current platform.
```

<a id="sym-598549"></a>

## UCommonInputSubsystem::SetCurrentInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 60 · prototype

```
UE_API void UCommonInputSubsystem::SetCurrentInputType(ECommonInputType NewInputType)
```

[Разбор связанной реализации](symbols-0599.md#sym-598429)

<a id="sym-598550"></a>

## UCommonInputSubsystem::GetCurrentGamepadName

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 63 · prototype

```
UE_API const FName UCommonInputSubsystem::GetCurrentGamepadName() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598430)

<a id="sym-598551"></a>

## UCommonInputSubsystem::SetGamepadInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 66 · prototype

```
UE_API void UCommonInputSubsystem::SetGamepadInputType(const FName InGamepadInputType)
```

[Разбор связанной реализации](symbols-0599.md#sym-598431)

<a id="sym-598552"></a>

## UCommonInputSubsystem::IsUsingPointerInput

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 69 · prototype

```
UE_API bool UCommonInputSubsystem::IsUsingPointerInput() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598432)

<a id="sym-598553"></a>

## UCommonInputSubsystem::ShouldShowInputKeys

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 73 · prototype

```
UE_API bool UCommonInputSubsystem::ShouldShowInputKeys() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598433)

Комментарий исходника

```
Should display indicators for the current input device on screen.  This is needed when capturing videos, but we don't want to reveal the capture source device.
```

<a id="sym-598554"></a>

## UCommonInputSubsystem::SetActionDomainTable

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 75 · function

```
void UCommonInputSubsystem::SetActionDomainTable(TObjectPtr<UCommonInputActionDomainTable> Table)
```

Выполняет присваивание ActionDomainTable из Table. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в ActionDomainTable значение Table
```

<a id="sym-598555"></a>

## UCommonInputSubsystem::GetActionDomainTable

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 77 · function

```
TObjectPtr<UCommonInputActionDomainTable> UCommonInputSubsystem::GetActionDomainTable() const
```

AST · строки 77–77

```
77 Возвращает ActionDomainTable
```

<a id="sym-598556"></a>

## UCommonInputSubsystem::IsMobileGamepadKey

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 80 · prototype

```
UE_API bool UCommonInputSubsystem::IsMobileGamepadKey(const FKey & InKey)
```

[Разбор связанной реализации](symbols-0599.md#sym-598443)

Комментарий исходника

```
Returns true if the specified key can be present on both a mobile device and mobile gamepads
```

<a id="sym-598557"></a>

## UCommonInputSubsystem::PlatformSupportsHardwareCursor

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 83 · prototype

```
UE_API bool UCommonInputSubsystem::PlatformSupportsHardwareCursor() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598436)

Комментарий исходника

```
Returns true if the current platform supports a hardware cursor
```

<a id="sym-598558"></a>

## UCommonInputSubsystem::SetCursorPosition

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 85 · prototype

```
UE_API void UCommonInputSubsystem::SetCursorPosition(FVector2D NewPosition,bool bForce)
```

[Разбор связанной реализации](symbols-0599.md#sym-598437)

<a id="sym-598559"></a>

## UCommonInputSubsystem::UpdateCursorPosition

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 87 · prototype

```
UE_API void UCommonInputSubsystem::UpdateCursorPosition(TSharedRef<FSlateUser> SlateUser,const FVector2D & NewPosition,bool bForce=false)
```

[Разбор связанной реализации](symbols-0599.md#sym-598438)

<a id="sym-598560"></a>

## UCommonInputSubsystem::GetIsGamepadSimulatedClick

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 90 · prototype

```
UE_API bool UCommonInputSubsystem::GetIsGamepadSimulatedClick() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598439)

Комментарий исходника

```
Getter
```

<a id="sym-598561"></a>

## UCommonInputSubsystem::SetIsGamepadSimulatedClick

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 93 · prototype

```
UE_API void UCommonInputSubsystem::SetIsGamepadSimulatedClick(bool bNewIsGamepadSimulatedClick)
```

[Разбор связанной реализации](symbols-0599.md#sym-598440)

Комментарий исходника

```
Setter
```

<a id="sym-598562"></a>

## UCommonInputSubsystem::GetOnPlatformInputSupportOverride

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 103 · function

```
FPlatformInputSupportOverrideDelegate & UCommonInputSubsystem::GetOnPlatformInputSupportOverride()
```

Границы Ctags · строки 103–103

```
103 Возвращает OnPlatformInputSupportOverride
```

<a id="sym-598563"></a>

## UCommonInputSubsystem::HadAnyChangeOfInputMethodInTheLastThrashingWindow

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 106 · prototype

```
UE_API bool UCommonInputSubsystem::HadAnyChangeOfInputMethodInTheLastThrashingWindow() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598419)

Комментарий исходника

```
Returns true if the input method changed in the last thrashing window. See UCommonInputSettings::GetInputMethodThrashingWindowInSeconds
```

<a id="sym-598564"></a>

## UCommonInputSubsystem::MakeInputProcessor

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 109 · prototype

```
UE_API TSharedPtr<FCommonInputPreprocessor> UCommonInputSubsystem::MakeInputProcessor()
```

[Разбор связанной реализации](symbols-0599.md#sym-598420)

<a id="sym-598565"></a>

## UCommonInputSubsystem::LockInput

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 111 · prototype

```
UE_API ECommonInputType UCommonInputSubsystem::LockInput(ECommonInputType InputToLock) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598421)

<a id="sym-598566"></a>

## UCommonInputSubsystem::BroadcastInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 114 · prototype

```
UE_API void UCommonInputSubsystem::BroadcastInputMethodChanged()
```

[Разбор связанной реализации](symbols-0599.md#sym-598424)

<a id="sym-598567"></a>

## UCommonInputSubsystem::Tick

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 120 · prototype

```
UE_API bool UCommonInputSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0599.md#sym-598434)

<a id="sym-598568"></a>

## UCommonInputSubsystem::ShouldShowInputKeysChanged

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 122 · prototype

```
UE_API void UCommonInputSubsystem::ShouldShowInputKeysChanged(IConsoleVariable * Var)
```

[Разбор связанной реализации](symbols-0599.md#sym-598435)

<a id="sym-598569"></a>

## UCommonInputSubsystem::ClampPositionToViewport

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 124 · prototype

```
UE_API FVector2D UCommonInputSubsystem::ClampPositionToViewport(const FVector2D & InPosition) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598441)

<a id="sym-598570"></a>

## UCommonInputSubsystem::PlatformSupportsInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 127 · prototype

```
UE_API bool UCommonInputSubsystem::PlatformSupportsInputType(ECommonInputType InInputType) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598442)

Комментарий исходника

```
Returns true if the current platform supports the input type
```

<a id="sym-598571"></a>

## UCommonInputSubsystem::CheckForInputMethodThrashing

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 129 · prototype

```
UE_API bool UCommonInputSubsystem::CheckForInputMethodThrashing(ECommonInputType NewInputType)
```

[Разбор связанной реализации](symbols-0599.md#sym-598425)

<a id="sym-598572"></a>

## UCommonInputSubsystem::RecalculateCurrentInputType

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 131 · prototype

```
UE_API void UCommonInputSubsystem::RecalculateCurrentInputType()
```

[Разбор связанной реализации](symbols-0599.md#sym-598426)

<a id="sym-598573"></a>

## UCommonInputSubsystem::HandleOnVirtualKeyboardShown

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 133 · prototype

```
void UCommonInputSubsystem::HandleOnVirtualKeyboardShown(FPlatformRect VkRect)
```

[Разбор связанной реализации](symbols-0599.md#sym-598427)

<a id="sym-598574"></a>

## UCommonInputSubsystem::HandleOnVirtualKeyboardHidden

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputSubsystem.h, строка 134 · prototype

```
void UCommonInputSubsystem::HandleOnVirtualKeyboardHidden()
```

[Разбор связанной реализации](symbols-0599.md#sym-598428)

<a id="sym-598575"></a>

## ENUM_RANGE_BY_COUNT

Plugins/Runtime/CommonUI/Source/CommonInput/Public/CommonInputTypeEnum.h, строка 17 · prototype

```
ENUM_RANGE_BY_COUNT(ECommonInputType,ECommonInputType::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-598576"></a>

## ICommonInputModule::Get

Plugins/Runtime/CommonUI/Source/CommonInput/Public/ICommonInputModule.h, строка 22 · function

```
ICommonInputModule & ICommonInputModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<ICommonInputModule>("CommonInput")
```

<a id="sym-598577"></a>

## ICommonInputModule::IsAvailable

Plugins/Runtime/CommonUI/Source/CommonInput/Public/ICommonInputModule.h, строка 32 · function

```
bool ICommonInputModule::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded("CommonInput")
```

<a id="sym-598578"></a>

## ICommonInputModule::GetSettings

Plugins/Runtime/CommonUI/Source/CommonInput/Public/ICommonInputModule.h, строка 40 · function

```
UCommonInputSettings & ICommonInputModule::GetSettings()
```

Границы Ctags · строки 40–46

```
42 Объявляет — ICommonInputModule& Module = IsInGameThread() ? Get() : FModuleManager::GetModuleChecked<ICommonInputModule>("CommonInput");
43 Объявляет — UCommonInputSettings* Settings = Module.GetSettingsInstance();
44 Вызывает check(Settings)
45 Возвращает *Settings
```

<a id="sym-598579"></a>

## ICommonInputModule::GetSettingsInstance

Plugins/Runtime/CommonUI/Source/CommonInput/Public/ICommonInputModule.h, строка 50 · prototype

```
UCommonInputSettings * ICommonInputModule::GetSettingsInstance() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-598580"></a>

## UAnalogSlider::UAnalogSlider

Plugins/Runtime/CommonUI/Source/CommonUI/Private/AnalogSlider.cpp, строка 15 · function

```
UAnalogSlider::UAnalogSlider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–23

```
16 Инициализирует — : Super(ObjectInitializer)
18 Вызывает SetOrientation(EOrientation::Orient_Horizontal)
19 Вызывает SetSliderBarColor(FLinearColor::White)
20 Вызывает SetSliderHandleColor(FLinearColor::White)
21 Вызывает SetStepSize(0.01f)
22 Записывает в IsFocusable значение true
```

<a id="sym-598581"></a>

## UAnalogSlider::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/AnalogSlider.cpp, строка 25 · function

```
TSharedRef<SWidget> UAnalogSlider::RebuildWidget()
```

AST · строки 25–45

```
27 Записывает в MySlider значение MyAnalogSlider = SNew(SAnalogSlider) .Style(&GetWidgetStyle()) .IsFocusable(IsFocusable) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureEnd)) .OnControllerCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnControllerCaptureBegin)) .OnControllerCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnControllerCaptureEnd)) .OnValueChanged(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChanged)) .OnAnalogCapture(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnAnalogCapture))
38 Если (UCommonInputSubsystem* CommonInputSubsystem = UCommonInputSubsystem::Get(GetOwningLocalPlayer()))
40   Вызывает MyAnalogSlider->SetUsingGamepad(CommonInputSubsystem->GetCurrentInputType() == ECommonInputType::Gamepad)
41   Вызывает CommonInputSubsystem->OnInputMethodChangedNative.AddUObject(this, &UAnalogSlider::HandleInputMethodChanged)
44 Возвращает MySlider.ToSharedRef()
```

<a id="sym-598582"></a>

## UAnalogSlider::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/AnalogSlider.cpp, строка 47 · function

```
void UAnalogSlider::SynchronizeProperties()
```

Передаёт управление Super::SynchronizeProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Super::SynchronizeProperties()
```

<a id="sym-598583"></a>

## UAnalogSlider::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/AnalogSlider.cpp, строка 52 · function

```
void UAnalogSlider::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 52–61

```
54 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
56 Вызывает MyAnalogSlider.Reset()
57 Если (UCommonInputSubsystem* CommonInputSubsystem = UCommonInputSubsystem::Get(GetOwningLocalPlayer()))
59   Вызывает CommonInputSubsystem->OnInputMethodChangedNative.RemoveAll(this)
```

<a id="sym-598584"></a>

## UAnalogSlider::HandleOnAnalogCapture

Plugins/Runtime/CommonUI/Source/CommonUI/Private/AnalogSlider.cpp, строка 63 · function

```
void UAnalogSlider::HandleOnAnalogCapture(float InValue)
```

Передаёт управление OnAnalogCapture.Broadcast с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает OnAnalogCapture.Broadcast(InValue)
```

<a id="sym-598585"></a>

## UAnalogSlider::HandleInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/AnalogSlider.cpp, строка 68 · function

```
void UAnalogSlider::HandleInputMethodChanged(ECommonInputType CurrentInputType)
```

Передаёт управление MyAnalogSlider->SetUsingGamepad с аргументами CurrentInputType == ECommonInputType::Gamepad. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает MyAnalogSlider->SetUsingGamepad(CurrentInputType == ECommonInputType::Gamepad)
```

<a id="sym-598586"></a>

## FCommonInputActionHandlerData::GetState

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionHandlerInterface.cpp, строка 7 · function

```
EInputActionState FCommonInputActionHandlerData::GetState(ECommonInputType InputType,const FName & GamepadName) const
```

AST · строки 7–19

```
9 Объявляет — const FCommonInputActionDataBase* InputActionData = CommonUI::GetInputActionData(InputActionRow);
10 Если (InputActionData)
12   Объявляет — const EInputActionState StateForInputType = InputActionData->GetInputTypeInfo(InputType, GamepadName).OverrrideState;
13   Если (StateForInputType != EInputActionState::Enabled)
15     Возвращает StateForInputType
18 Возвращает State
```

<a id="sym-598587"></a>

## UCommonActionHandlerInterface::UCommonActionHandlerInterface

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionHandlerInterface.cpp, строка 21 · function

```
UCommonActionHandlerInterface::UCommonActionHandlerInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–25

```
22 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-598588"></a>

## UCommonActionWidget::UCommonActionWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 23 · function

```
UCommonActionWidget::UCommonActionWidget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–27

```
24 Инициализирует — : Super(ObjectInitializer)
26 Записывает в IconRimBrush значение *FStyleDefaults::GetNoBrush()
```

<a id="sym-598589"></a>

## UCommonActionWidget::Serialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 29 · function

```
void UCommonActionWidget::Serialize(FArchive & Ar)
```

AST · строки 29–43

```
31 Вызывает Super::Serialize(Ar)
33 Ветка препроцессора — #if WITH_EDITOR
34   Если (Ar.IsLoading())
36     Если (!InputActionDataRow_DEPRECATED.IsNull())
38       Вызывает InputActions.Add(InputActionDataRow_DEPRECATED)
39       Записывает в InputActionDataRow_DEPRECATED значение FDataTableRowHandle()
```

<a id="sym-598590"></a>

## UCommonActionWidget::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 45 · function

```
TSharedRef<SWidget> UCommonActionWidget::RebuildWidget()
```

AST · строки 45–94

```
47 Если (!IsDesignTime() && ProgressDynamicMaterial == nullptr)
49   Объявляет — UMaterialInstanceDynamic* const ParentMaterialDynamic = Cast<UMaterialInstanceDynamic>(ProgressMaterialBrush.GetResourceObject());
50   Если (ParentMaterialDynamic == nullptr)
52     Объявляет — UMaterialInterface* ParentMaterial = Cast<UMaterialInterface>(ProgressMaterialBrush.GetResourceObject());
53     Если (ParentMaterial)
55       Записывает в ProgressDynamicMaterial значение UMaterialInstanceDynamic::Create(ParentMaterial, nullptr)
56       Вызывает ProgressMaterialBrush.SetResourceObject(ProgressDynamicMaterial)
58     Иначе
60       Записывает в ProgressDynamicMaterial значение nullptr
65 Записывает в MyKeyBox значение SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center)
69 Вызывает MyKeyBox->SetContent( SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(MyIconRim, SImage) .Image(&IconRimBrush) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(MyProgressImage, SImage) .Image(&ProgressMaterialBrush) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(MyIcon, SImage) .Image(&Icon) ])
93 Возвращает MyKeyBox.ToSharedRef()
```

<a id="sym-598591"></a>

## UCommonActionWidget::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 96 · function

```
void UCommonActionWidget::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 96–104

```
98 Вызывает MyProgressImage.Reset()
99 Вызывает MyIcon.Reset()
100 Вызывает MyKeyBox.Reset()
102 Вызывает ListenToInputMethodChanged(false)
103 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
```

<a id="sym-598592"></a>

## UCommonActionWidget::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 106 · function

```
void UCommonActionWidget::SynchronizeProperties()
```

AST · строки 106–114

```
108 Вызывает Super::SynchronizeProperties()
110 Если (MyKeyBox.IsValid() && IsDesignTime())
112   Вызывает UpdateActionWidget()
```

<a id="sym-598593"></a>

## UCommonActionWidget::GetIcon

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 116 · function

```
FSlateBrush UCommonActionWidget::GetIcon() const
```

AST с фрагментами · строки 116–156

```
118 Если (!IsDesignTime())
120   Если (const UCommonInputSubsystem* CommonInputSubsystem = GetInputSubsystem())
122     Возвращает EnhancedInputAction && CommonUI::IsEnhancedInputSupportEnabled() ? CommonUI::GetIconForEnhancedInputAction(CommonInputSubsystem, EnhancedInputAction) : CommonUI::GetIconForInputActions(CommonInputSubsystem, InputActions)
127 Ветка препроцессора — #if WITH_EDITORONLY_DATA
128   Операция — else { if (DesignTimeKey.IsValid()) { ECommonInputType Dummy; FName OutDefaultGamepadName; FCommonInputBase::GetCurrentPlatformDefaults(Dummy, OutDefaultGamepadName); ECommonInputType KeyInputType = ECommonInputType::MouseAndKeyboard; if (DesignTimeKey.IsGamepadKey()) { KeyInputType = ECommonInputType::Gamepad; } else if (DesignTimeKey.IsTouch()) { KeyInputType = ECommonInputType::Touch; } FSlateBrush InputBrush; if (UCommonInputPlatformSettings::Get()->TryGetInputBrush(InputBrush, TArray<FKey> { DesignTimeKey }, KeyInputType, OutDefaultGamepadName)) { return InputBrush; } } }
155 Возвращает *FStyleDefaults::GetNoBrush()
```

<a id="sym-598594"></a>

## UCommonActionWidget::GetInputSubsystem

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 158 · function

```
UCommonInputSubsystem * UCommonActionWidget::GetInputSubsystem() const
```

AST · строки 158–165

```
162 Объявляет — const ULocalPlayer* BoundLocalPlayer = DisplayedBindingHandle.GetBoundLocalPlayer();
163 Объявляет — const ULocalPlayer* BindingOwner = BoundLocalPlayer ? BoundLocalPlayer : GetOwningLocalPlayer();
164 Возвращает UCommonInputSubsystem::Get(BindingOwner)
```

<a id="sym-598595"></a>

## UCommonActionWidget::GetInputActionData

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 167 · function

```
const FCommonInputActionDataBase * UCommonActionWidget::GetInputActionData() const
```

AST · строки 167–176

```
169 Если (InputActions.Num() > 0)
171   Объявляет — const FCommonInputActionDataBase* InputActionData = CommonUI::GetInputActionData(InputActions[0]);
172   Возвращает InputActionData
175 Возвращает nullptr
```

<a id="sym-598596"></a>

## UCommonActionWidget::GetDisplayText

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 178 · function

```
FText UCommonActionWidget::GetDisplayText() const
```

AST · строки 178–200

```
180 Если (EnhancedInputAction && CommonUI::IsEnhancedInputSupportEnabled())
182   Возвращает EnhancedInputAction->ActionDescription
185 Объявляет — const UCommonInputSubsystem* CommonInputSubsystem = GetInputSubsystem();
186 Если (GetGameInstance() && CommonInputSubsystem)
188   Если (const FCommonInputActionDataBase* InputActionData = GetInputActionData())
190     Объявляет — const FCommonInputTypeInfo& InputTypeInfo = InputActionData->GetCurrentInputTypeInfo(CommonInputSubsystem);
192     Если (InputTypeInfo.bActionRequiresHold)
194       Возвращает InputActionData->HoldDisplayName
196     Возвращает InputActionData->DisplayName
199 Возвращает FText()
```

<a id="sym-598597"></a>

## UCommonActionWidget::GetIconDynamicMaterial

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 202 · function

```
UMaterialInstanceDynamic * UCommonActionWidget::GetIconDynamicMaterial()
```

AST · строки 202–222

```
204 Если (UMaterialInterface* Material = Cast<UMaterialInterface>(Icon.GetResourceObject()))
206   Объявляет — UMaterialInstanceDynamic* DynamicMaterial = Cast<UMaterialInstanceDynamic>(Material);
208   Если (!DynamicMaterial)
210     Записывает в DynamicMaterial значение UMaterialInstanceDynamic::Create(Material, this)
211     Вызывает Icon.SetResourceObject(DynamicMaterial)
213     Если (MyIcon.IsValid())
215       Вызывает MyIcon->InvalidateImage()
218   Возвращает DynamicMaterial
221 Возвращает nullptr
```

<a id="sym-598598"></a>

## UCommonActionWidget::IsHeldAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 224 · function

```
bool UCommonActionWidget::IsHeldAction() const
```

AST · строки 224–250

```
226 Если (EnhancedInputAction && CommonUI::IsEnhancedInputSupportEnabled())
228   Перебор — for (const TObjectPtr<UInputTrigger>& Trigger : EnhancedInputAction->Triggers)
230     Если (Trigger != nullptr && EnumHasAnyFlags(Trigger->GetSupportedTriggerEvents(), ETriggerEventsSupported::Ongoing))
232       Возвращает true
236   Возвращает false
239 Объявляет — const UCommonInputSubsystem* CommonInputSubsystem = GetInputSubsystem();
240 Если (GetGameInstance() && CommonInputSubsystem)
242   Если (const FCommonInputActionDataBase* InputActionData = GetInputActionData())
244     Объявляет — const FCommonInputTypeInfo& InputTypeInfo = InputActionData->GetCurrentInputTypeInfo(CommonInputSubsystem);
246     Возвращает InputTypeInfo.bActionRequiresHold
249 Возвращает false
```

<a id="sym-598599"></a>

## UCommonActionWidget::SetEnhancedInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 252 · function

```
void UCommonActionWidget::SetEnhancedInputAction(UInputAction * InInputAction)
```

AST · строки 252–258

```
254 Вызывает UpdateBindingHandleInternal(FUIActionBindingHandle())
255 Записывает в EnhancedInputAction значение InInputAction
256 Вызывает InputActions.Reset()
257 Вызывает UpdateActionWidget()
```

<a id="sym-598600"></a>

## UCommonActionWidget::GetEnhancedInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 260 · function

```
const UInputAction * UCommonActionWidget::GetEnhancedInputAction() const
```

AST · строки 260–263

```
262 Возвращает EnhancedInputAction
```

<a id="sym-598601"></a>

## UCommonActionWidget::SetInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 265 · function

```
void UCommonActionWidget::SetInputAction(FDataTableRowHandle InputActionRow)
```

AST · строки 265–273

```
267 Вызывает UpdateBindingHandleInternal(FUIActionBindingHandle())
268 Записывает в EnhancedInputAction значение nullptr
269 Вызывает InputActions.Reset()
270 Вызывает InputActions.Add(InputActionRow)
272 Вызывает UpdateActionWidget()
```

<a id="sym-598602"></a>

## UCommonActionWidget::SetInputActionBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 275 · function

```
void UCommonActionWidget::SetInputActionBinding(FUIActionBindingHandle BindingHandle)
```

AST · строки 275–295

```
277 Вызывает UpdateBindingHandleInternal(BindingHandle)
278 Если (TSharedPtr<FUIActionBinding> Binding = FUIActionBinding::FindBinding(BindingHandle))
280   Вызывает InputActions.Reset()
282   Объявляет — const UInputAction* InputAction = Binding->InputAction.Get();
283   Если (CommonUI::IsEnhancedInputSupportEnabled() && InputAction)
285     Записывает в EnhancedInputAction значение const_cast<UInputAction*>(InputAction)
287   Иначе
289     Записывает в EnhancedInputAction значение nullptr
290     Вызывает InputActions.Add(Binding->LegacyActionTableRow)
293   Вызывает UpdateActionWidget()
```

<a id="sym-598603"></a>

## UCommonActionWidget::SetInputActions

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 297 · function

```
void UCommonActionWidget::SetInputActions(TArray<FDataTableRowHandle> InInputActions)
```

AST · строки 297–304

```
299 Вызывает UpdateBindingHandleInternal(FUIActionBindingHandle())
300 Записывает в EnhancedInputAction значение nullptr
301 Записывает в InputActions значение InInputActions
303 Вызывает UpdateActionWidget()
```

<a id="sym-598604"></a>

## UCommonActionWidget::SetIconRimBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 306 · function

```
void UCommonActionWidget::SetIconRimBrush(FSlateBrush InIconRimBrush)
```

Выполняет присваивание IconRimBrush из InIconRimBrush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–309

```
308 Записывает в IconRimBrush значение InIconRimBrush
```

<a id="sym-598605"></a>

## UCommonActionWidget::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 311 · function

```
void UCommonActionWidget::OnWidgetRebuilt()
```

AST · строки 311–316

```
313 Вызывает Super::OnWidgetRebuilt()
314 Вызывает UpdateActionWidget()
315 Вызывает ListenToInputMethodChanged()
```

<a id="sym-598606"></a>

## UCommonActionWidget::UpdateBindingHandleInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 318 · function

```
void UCommonActionWidget::UpdateBindingHandleInternal(FUIActionBindingHandle BindingHandle)
```

AST · строки 318–327

```
320 Если (DisplayedBindingHandle != BindingHandle && (DisplayedBindingHandle.IsValid() || BindingHandle.IsValid()))
323   Вызывает ListenToInputMethodChanged(false)
324   Записывает в DisplayedBindingHandle значение BindingHandle
325   Вызывает ListenToInputMethodChanged(true)
```

<a id="sym-598607"></a>

## UCommonActionWidget::UpdateActionWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 329 · function

```
void UCommonActionWidget::UpdateActionWidget()
```

AST · строки 329–391

```
331 Если (GetWorld())
333   Объявляет — const UCommonInputSubsystem* CommonInputSubsystem = GetInputSubsystem();
334   Если (IsDesignTime() || (GetGameInstance() && CommonInputSubsystem && CommonInputSubsystem->ShouldShowInputKeys()))
336     Если (ShouldUpdateActionWidgetIcon())
338       Записывает в Icon значение GetIcon()
340       Если (Icon.DrawAs == ESlateBrushDrawType::NoDrawType)
342         Если (!IsDesignTime())
344           Вызывает SetVisibility(ESlateVisibility::Collapsed)
347       Иначе
347         Если (MyIcon.IsValid())
349           Вызывает MyIcon->SetImage(&Icon)
350           Вызывает OnInputIconUpdated.Broadcast()
352           Если (GetVisibility() != ESlateVisibility::Collapsed)
356             Вызывает MyIcon->Invalidate(EInvalidateWidgetReason::Layout)
359           Если (MyProgressImage.IsValid())
361             Если (IsHeldAction())
363               Вызывает MyProgressImage->SetVisibility(EVisibility::SelfHitTestInvisible)
365             Иначе
367               Вызывает MyProgressImage->SetVisibility(EVisibility::Collapsed)
371           Если (MyKeyBox.IsValid())
373             Вызывает MyKeyBox->Invalidate(EInvalidateWidget::LayoutAndVolatility)
376           Если (!IsDesignTime())
378             Вызывает SetVisibility(ESlateVisibility::SelfHitTestInvisible)
381           Завершает вызов без значения
386   Если (!IsDesignTime())
388     Вызывает SetVisibility(ESlateVisibility::Collapsed)
```

<a id="sym-598608"></a>

## UCommonActionWidget::ShouldUpdateActionWidgetIcon

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 393 · function

```
bool UCommonActionWidget::ShouldUpdateActionWidgetIcon() const
```

AST · строки 393–410

```
395 Если (bAlwaysHideOverride)
397   Возвращает false
400 Объявляет — const FCommonInputActionDataBase* InputActionData = GetInputActionData();
401 Объявляет — const bool bIsEnhancedInputAction = EnhancedInputAction && CommonUI::IsEnhancedInputSupportEnabled();
403 Ветка препроцессора — #if WITH_EDITORONLY_DATA
404   Объявляет — const bool bIsDesignPreview = IsDesignTime();
405   Ветка препроцессора — #else
406     Объявляет — const bool bIsDesignPreview = false;
409 Возвращает InputActionData || bIsEnhancedInputAction || bIsDesignPreview
```

<a id="sym-598609"></a>

## UCommonActionWidget::ListenToInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 412 · function

```
void UCommonActionWidget::ListenToInputMethodChanged(bool bListen)
```

AST · строки 412–439

```
414 Если (UCommonInputSubsystem* CommonInputSubsystem = GetInputSubsystem())
416   Вызывает CommonInputSubsystem->OnInputMethodChangedNative.RemoveAll(this)
417   Если (bListen)
419     Вызывает CommonInputSubsystem->OnInputMethodChangedNative.AddUObject(this, &ThisClass::HandleInputMethodChanged)
423 Если (CommonUI::IsEnhancedInputSupportEnabled())
425   Объявляет — const ULocalPlayer* BoundLocalPlayer = DisplayedBindingHandle.GetBoundLocalPlayer();
426   Объявляет — const ULocalPlayer* LocalPlayer = BoundLocalPlayer ? BoundLocalPlayer : GetOwningLocalPlayer();
427   Если (UEnhancedInputLocalPlayerSubsystem* EnhancedInputLocalPlayerSubsystem = ULocalPlayer::GetSubsystem<UEnhancedInputLocalPlayerSubsystem>(LocalPlayer))
429     Если (bListen)
431       Вызывает EnhancedInputLocalPlayerSubsystem->ControlMappingsRebuiltDelegate.AddUniqueDynamic(this, &UCommonActionWidget::OnEnhancedInputMappingsRebuilt)
433     Иначе
435       Вызывает EnhancedInputLocalPlayerSubsystem->ControlMappingsRebuiltDelegate.RemoveDynamic(this, &UCommonActionWidget::OnEnhancedInputMappingsRebuilt)
```

<a id="sym-598610"></a>

## UCommonActionWidget::HandleInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 441 · function

```
void UCommonActionWidget::HandleInputMethodChanged(ECommonInputType InInputType)
```

AST · строки 441–445

```
443 Вызывает UpdateActionWidget()
444 Вызывает OnInputMethodChanged.Broadcast(InInputType==ECommonInputType::Gamepad)
```

<a id="sym-598611"></a>

## UCommonActionWidget::OnEnhancedInputMappingsRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 447 · function

```
void UCommonActionWidget::OnEnhancedInputMappingsRebuilt()
```

Передаёт управление UpdateActionWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 447–450

```
449 Вызывает UpdateActionWidget()
```

<a id="sym-598612"></a>

## UCommonActionWidget::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 453 · function

```
const FText UCommonActionWidget::GetPaletteCategory()
```

AST · строки 453–456

```
455 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-598613"></a>

## UCommonActionWidget::OnActionProgress

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 459 · function

```
void UCommonActionWidget::OnActionProgress(float HeldPercent)
```

AST · строки 459–465

```
461 Если (ProgressDynamicMaterial && !ProgressMaterialParam.IsNone())
463   Вызывает ProgressDynamicMaterial->SetScalarParameterValue(ProgressMaterialParam, HeldPercent)
```

<a id="sym-598614"></a>

## UCommonActionWidget::OnActionComplete

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 467 · function

```
void UCommonActionWidget::OnActionComplete()
```

AST · строки 467–473

```
469 Если (ProgressDynamicMaterial && !ProgressMaterialParam.IsNone())
471   Вызывает ProgressDynamicMaterial->SetScalarParameterValue(ProgressMaterialParam, 0.f)
```

<a id="sym-598615"></a>

## UCommonActionWidget::SetProgressMaterial

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 475 · function

```
void UCommonActionWidget::SetProgressMaterial(const FSlateBrush & InProgressMaterialBrush,const FName & InProgressMaterialParam)
```

AST · строки 475–495

```
477 Записывает в ProgressMaterialBrush значение InProgressMaterialBrush
478 Записывает в ProgressMaterialParam значение InProgressMaterialParam
480 Объявляет — UMaterialInterface* ParentMaterial = Cast<UMaterialInterface>(ProgressMaterialBrush.GetResourceObject());
481 Если (ParentMaterial)
483   Записывает в ProgressDynamicMaterial значение UMaterialInstanceDynamic::Create(ParentMaterial, nullptr)
484   Вызывает ProgressMaterialBrush.SetResourceObject(ProgressDynamicMaterial)
486 Иначе
488   Записывает в ProgressDynamicMaterial значение nullptr
491 Если (MyProgressImage.IsValid())
493   Вызывает MyProgressImage->SetImage(&ProgressMaterialBrush)
```

<a id="sym-598616"></a>

## UCommonActionWidget::SetHidden

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActionWidget.cpp, строка 497 · function

```
void UCommonActionWidget::SetHidden(bool bAlwaysHidden)
```

AST · строки 497–501

```
499 Записывает в bAlwaysHideOverride значение bAlwaysHidden
500 Вызывает UpdateActionWidget()
```

<a id="sym-598617"></a>

## UCommonActivatableWidget::NativeConstruct

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 30 · function

```
void UCommonActivatableWidget::NativeConstruct()
```

AST · строки 30–59

```
32 Вызывает Super::NativeConstruct()
34 Если (bIsBackHandler)
36   Если (CommonUI::IsEnhancedInputSupportEnabled() && ICommonInputModule::GetSettings().GetEnhancedInputBackAction())
38     Объявляет — FBindUIActionArgs BindArgs(ICommonInputModule::GetSettings().GetEnhancedInputBackAction(), FSimpleDelegate::CreateUObject(this, &UCommonActivatableWidget::HandleBackAction));
39     Записывает в BindArgs.bDisplayInActionBar значение bIsBackActionDisplayedInActionBar
40     Записывает в BindArgs.OverrideDisplayName значение OverrideBackActionDisplayName
42     Записывает в DefaultBackActionHandle значение RegisterUIActionBinding(BindArgs)
44   Иначе
46     Объявляет — FBindUIActionArgs BindArgs(ICommonInputModule::GetSettings().GetDefaultBackAction(), FSimpleDelegate::CreateUObject(this, &UCommonActivatableWidget::HandleBackAction));
47     Записывает в BindArgs.bDisplayInActionBar значение bIsBackActionDisplayedInActionBar
48     Записывает в BindArgs.OverrideDisplayName значение OverrideBackActionDisplayName
50     Записывает в DefaultBackActionHandle значение RegisterUIActionBinding(BindArgs)
54 Если (bAutoActivate)
56   Вызывает UE_LOGF(LogCommonUI, Verbose, "[%ls] auto-activated", *GetName())
57   Вызывает ActivateWidget()
```

<a id="sym-598618"></a>

## UCommonActivatableWidget::NativeDestruct

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 61 · function

```
void UCommonActivatableWidget::NativeDestruct()
```

AST · строки 61–75

```
63 Если (UGameInstance* GameInstance = GetGameInstance<UGameInstance>())
67   Вызывает DeactivateWidget()
69 Вызывает Super::NativeDestruct()
71 Если (DefaultBackActionHandle.IsValid())
73   Вызывает DefaultBackActionHandle.Unregister()
```

<a id="sym-598619"></a>

## UCommonActivatableWidget::GetDesiredFocusTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 77 · function

```
UWidget * UCommonActivatableWidget::GetDesiredFocusTarget() const
```

Возвращает результат NativeGetDesiredFocusTarget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает NativeGetDesiredFocusTarget()
```

<a id="sym-598620"></a>

## UCommonActivatableWidget::ClearFocusRestorationTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 82 · function

```
void UCommonActivatableWidget::ClearFocusRestorationTarget()
```

AST · строки 82–88

```
84 Если (TSharedPtr<FActivatableTreeNode> PinnedTreeNode = InputTreeNode.Pin())
86   Вызывает PinnedTreeNode->ClearFocusRestorationTarget()
```

<a id="sym-598621"></a>

## UCommonActivatableWidget::GetActivationMetadata

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 90 · function

```
TOptional<FActivationMetadata> UCommonActivatableWidget::GetActivationMetadata() const
```

AST · строки 90–93

```
92 Возвращает TOptional<FActivationMetadata>()
```

<a id="sym-598622"></a>

## UCommonActivatableWidget::NativeGetDesiredFocusTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 95 · function

```
UWidget * UCommonActivatableWidget::NativeGetDesiredFocusTarget() const
```

AST · строки 95–107

```
98 Объявляет — UWidget* DesiredFocusTarget = BP_GetDesiredFocusTarget();
100 Если (!DesiredFocusTarget)
103   Записывает в DesiredFocusTarget значение GetDesiredFocusWidget()
106 Возвращает DesiredFocusTarget
```

<a id="sym-598623"></a>

## UCommonActivatableWidget::GetDesiredInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 109 · function

```
TOptional<FUIInputConfig> UCommonActivatableWidget::GetDesiredInputConfig() const
```

AST · строки 109–119

```
112 Если (GetClass()->IsFunctionImplementedInScript(GET_FUNCTION_NAME_CHECKED(UCommonActivatableWidget, BP_GetDesiredInputConfig)))
114   Возвращает BP_GetDesiredInputConfig()
118 Возвращает TOptional<FUIInputConfig>()
```

<a id="sym-598624"></a>

## UCommonActivatableWidget::RequestRefreshFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 121 · function

```
void UCommonActivatableWidget::RequestRefreshFocus()
```

Передаёт управление OnRequestRefreshFocusEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает OnRequestRefreshFocusEvent.Broadcast()
```

<a id="sym-598625"></a>

## UCommonActivatableWidget::ActivateWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 126 · function

```
void UCommonActivatableWidget::ActivateWidget()
```

AST · строки 126–132

```
128 Если (!bIsActive)
130   Вызывает InternalProcessActivation()
```

<a id="sym-598626"></a>

## UCommonActivatableWidget::InternalProcessActivation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 134 · function

```
void UCommonActivatableWidget::InternalProcessActivation()
```

AST · строки 134–140

```
136 Вызывает UE_LOGF(LogCommonUI, Verbose, "[%ls] -> Activated", *GetName())
138 Записывает в bIsActive значение true
139 Вызывает NativeOnActivated()
```

<a id="sym-598627"></a>

## UCommonActivatableWidget::DeactivateWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 142 · function

```
void UCommonActivatableWidget::DeactivateWidget()
```

AST · строки 142–148

```
144 Если (bIsActive)
146   Вызывает InternalProcessDeactivation()
```

<a id="sym-598628"></a>

## UCommonActivatableWidget::SetBindVisibilities

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 150 · function

```
void UCommonActivatableWidget::SetBindVisibilities(ESlateVisibility OnActivatedVisibility,ESlateVisibility OnDeactivatedVisibility,bool bInAllActive)
```

AST · строки 150–155

```
152 Записывает в ActivatedBindVisibility значение OnActivatedVisibility
153 Записывает в DeactivatedBindVisibility значение OnDeactivatedVisibility
154 Записывает в bAllActive значение bInAllActive
```

<a id="sym-598629"></a>

## UCommonActivatableWidget::BindVisibilityToActivation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 157 · function

```
void UCommonActivatableWidget::BindVisibilityToActivation(UCommonActivatableWidget * ActivatableWidget)
```

AST · строки 157–167

```
159 Если (ActivatableWidget && !VisibilityBoundWidgets.Contains(ActivatableWidget))
161   Вызывает VisibilityBoundWidgets.Add(ActivatableWidget)
162   Вызывает ActivatableWidget->OnActivated().AddUObject(this, &UCommonActivatableWidget::HandleVisibilityBoundWidgetActivations)
163   Вызывает ActivatableWidget->OnDeactivated().AddUObject(this, &UCommonActivatableWidget::HandleVisibilityBoundWidgetActivations)
165   Вызывает HandleVisibilityBoundWidgetActivations()
```

<a id="sym-598630"></a>

## UCommonActivatableWidget::InternalProcessDeactivation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 169 · function

```
void UCommonActivatableWidget::InternalProcessDeactivation()
```

AST · строки 169–175

```
171 Вызывает UE_LOGF(LogCommonUI, Verbose, "[%ls] -> Deactivated", *GetName())
173 Записывает в bIsActive значение false
174 Вызывает NativeOnDeactivated()
```

<a id="sym-598631"></a>

## UCommonActivatableWidget::GetInputTreeNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 177 · function

```
TWeakPtr<FActivatableTreeNode> UCommonActivatableWidget::GetInputTreeNode() const
```

AST · строки 177–180

```
179 Возвращает InputTreeNode
```

<a id="sym-598632"></a>

## UCommonActivatableWidget::RegisterInputTreeNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 182 · function

```
void UCommonActivatableWidget::RegisterInputTreeNode(const TSharedPtr<FActivatableTreeNode> & OwnerNode)
```

Выполняет присваивание InputTreeNode из OwnerNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–185

```
184 Записывает в InputTreeNode значение OwnerNode
```

<a id="sym-598633"></a>

## UCommonActivatableWidget::ClearActiveHoldInputs

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 187 · function

```
void UCommonActivatableWidget::ClearActiveHoldInputs()
```

AST · строки 187–206

```
189 Если (InputTreeNode.IsValid())
191   Объявляет — TSharedPtr<FActivatableTreeNode> Node = InputTreeNode.Pin();
192   Если (Node->HasHoldBindings())
194     Объявляет — const TArray<FUIActionBindingHandle>& NodeActionBindings = Node->GetActionBindings();
195     Перебор — for (const FUIActionBindingHandle& Handle : NodeActionBindings)
197       Объявляет — const TSharedPtr<FUIActionBinding>& UIActionBinding = FUIActionBinding::FindBinding(Handle);
198       Если (UIActionBinding.IsValid() && UIActionBinding->IsHoldActive())
200         Вызывает UIActionBinding->CancelHold()
201         Вызывает UIActionBinding->OnHoldActionProgressed.Broadcast(0.0f)
```

<a id="sym-598634"></a>

## UCommonActivatableWidget::GetCalculatedActionDomain

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 208 · function

```
TObjectPtr<UCommonInputActionDomain> UCommonActivatableWidget::GetCalculatedActionDomain()
```

AST · строки 208–245

```
210 Если (CalculatedActionDomainCache.IsSet())
212   Возвращает CalculatedActionDomainCache.GetValue().Get()
215 Объявляет — const ULocalPlayer* OwningLocalPlayer = GetOwningLocalPlayer();
216 Объявляет — TSharedPtr<SWidget> CurrentWidget = GetCachedWidget();
217 Цикл с условием — while (CurrentWidget)
219   Если (CurrentWidget->GetMetaData<FCommonActivatableSlateMetaData>().IsValid())
221     Объявляет — const TSharedPtr<ICommonInputActionDomainMetaData> Metadata = CurrentWidget->GetMetaData<ICommonInputActionDomainMetaData>();
222     Если (Metadata.IsValid())
224       Объявляет — UCommonInputActionDomain* ActionDomain = Metadata->ActionDomain.Get();
225       Записывает в CalculatedActionDomainCache значение ActionDomain
226       Возвращает ActionDomain
229     Если (UCommonActivatableWidget* CurrentActivatable = Cast<UCommonActivatableWidget>(StaticCastSharedPtr<SObjectWidget>(CurrentWidget)->GetWidgetObject()))
231       Если (CurrentActivatable->bOverrideActionDomain)
233         Объявляет — UCommonInputActionDomain* CurrentActionDomain = CurrentActivatable->GetOwningLocalPlayer() == OwningLocalPlayer ? CurrentActivatable->ActionDomainOverride.Get() : nullptr;
234         Записывает в CalculatedActionDomainCache значение CurrentActionDomain
235         Возвращает CurrentActionDomain
240   Записывает в CurrentWidget значение CurrentWidget->GetParentWidget()
243 Записывает в CalculatedActionDomainCache значение nullptr
244 Возвращает nullptr
```

<a id="sym-598635"></a>

## UCommonActivatableWidget::ResetCalculatedActionDomainCache

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 247 · function

```
void UCommonActivatableWidget::ResetCalculatedActionDomainCache()
```

Передаёт управление CalculatedActionDomainCache.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает CalculatedActionDomainCache.Reset()
```

<a id="sym-598636"></a>

## UCommonActivatableWidget::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 252 · function

```
TSharedRef<SWidget> UCommonActivatableWidget::RebuildWidget()
```

AST · строки 252–262

```
256 Если (!IsDesignTime())
258   Вызывает OnRebuilding.Broadcast(*this)
261 Возвращает Super::RebuildWidget()
```

<a id="sym-598637"></a>

## UCommonActivatableWidget::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 264 · function

```
void UCommonActivatableWidget::OnWidgetRebuilt()
```

AST · строки 264–273

```
266 Вызывает Super::OnWidgetRebuilt()
268 Объявляет — TSharedPtr<SObjectWidget> GCWidget = MyGCWidget.Pin();
269 Если (GCWidget.IsValid() && !GCWidget->GetMetaData<FCommonActivatableSlateMetaData>().IsValid())
271   Вызывает GCWidget->AddMetadata(MakeShared<FCommonActivatableSlateMetaData>())
```

<a id="sym-598638"></a>

## UCommonActivatableWidget::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 275 · function

```
void UCommonActivatableWidget::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 275–279

```
277 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
278 Вызывает OnSlateReleased().Broadcast()
```

<a id="sym-598639"></a>

## UCommonActivatableWidget::NativeOnActivated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 281 · function

```
void UCommonActivatableWidget::NativeOnActivated()
```

AST · строки 281–296

```
283 Если (ensureMsgf(bIsActive, TEXT("[%s] has called NativeOnActivated, but isn't actually activated! Never call this directly - call ActivateWidget()"), *GetName()))
285   Если (bSetVisibilityOnActivated)
287     Вызывает SetVisibility(ActivatedVisibility)
288     Вызывает UE_LOGF(LogCommonUI, Verbose, "[%ls] set visibility to [%ls] on activation", *GetName(), *StaticEnum<ESlateVisibility>()->GetDisplayValueAsText(ActivatedVisibility).ToString())
291   Вызывает ActivateMappingContext()
292   Вызывает BP_OnActivated()
293   Вызывает OnActivated().Broadcast()
294   Вызывает BP_OnWidgetActivated.Broadcast()
```

<a id="sym-598640"></a>

## UCommonActivatableWidget::NativeOnDeactivated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 298 · function

```
void UCommonActivatableWidget::NativeOnDeactivated()
```

AST · строки 298–317

```
300 Если (ensure(!bIsActive))
302   Если (bSetVisibilityOnDeactivated)
304     Вызывает SetVisibility(DeactivatedVisibility)
305     Вызывает UE_LOGF(LogCommonUI, Verbose, "[%ls] set visibility to [%ls] on deactivation", *GetName(), *StaticEnum<ESlateVisibility>()->GetDisplayValueAsText(DeactivatedVisibility).ToString())
308   Вызывает DeactivateMappingContext()
311   Вызывает ClearActiveHoldInputs()
313   Вызывает BP_OnDeactivated()
314   Вызывает OnDeactivated().Broadcast()
315   Вызывает BP_OnWidgetDeactivated.Broadcast()
```

<a id="sym-598641"></a>

## UCommonActivatableWidget::ActivateMappingContext

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 319 · function

```
void UCommonActivatableWidget::ActivateMappingContext()
```

AST · строки 319–331

```
321 Если (CommonUI::IsEnhancedInputSupportEnabled() && InputMapping)
323   Если (const ULocalPlayer* LocalPlayer = GetOwningLocalPlayer())
325     Если (UEnhancedInputLocalPlayerSubsystem* InputSystem = LocalPlayer->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>())
327       Вызывает InputSystem->AddMappingContext(InputMapping, InputMappingPriority)
```

<a id="sym-598642"></a>

## UCommonActivatableWidget::DeactivateMappingContext

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 333 · function

```
void UCommonActivatableWidget::DeactivateMappingContext()
```

AST · строки 333–345

```
335 Если (CommonUI::IsEnhancedInputSupportEnabled() && InputMapping)
337   Если (const ULocalPlayer* LocalPlayer = GetOwningLocalPlayer())
339     Если (UEnhancedInputLocalPlayerSubsystem* InputSystem = LocalPlayer->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>())
341       Вызывает InputSystem->RemoveMappingContext(InputMapping)
```

<a id="sym-598643"></a>

## UCommonActivatableWidget::NativeOnHandleBackAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 347 · function

```
bool UCommonActivatableWidget::NativeOnHandleBackAction()
```

AST · строки 347–360

```
349 Если (bIsBackHandler)
351   Если (!BP_OnHandleBackAction())
354     Вызывает UE_LOGF(LogCommonUI, Verbose, "[%ls] handled back with default implementation. Deactivating immediately.", *GetName())
355     Вызывает DeactivateWidget()
357   Возвращает true
359 Возвращает false
```

<a id="sym-598644"></a>

## UCommonActivatableWidget::HandleBackAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 362 · function

```
void UCommonActivatableWidget::HandleBackAction()
```

Передаёт управление NativeOnHandleBackAction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает NativeOnHandleBackAction()
```

<a id="sym-598645"></a>

## UCommonActivatableWidget::HandleVisibilityBoundWidgetActivations

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 367 · function

```
void UCommonActivatableWidget::HandleVisibilityBoundWidgetActivations()
```

AST · строки 367–397

```
369 Объявляет — ESlateVisibility OldDeactivatedVisibility = DeactivatedBindVisibility;
370 Записывает в OldDeactivatedVisibility значение bSetVisibilityOnActivated && IsActivated() ? ActivatedVisibility : OldDeactivatedVisibility
371 Записывает в OldDeactivatedVisibility значение bSetVisibilityOnDeactivated && !IsActivated() ? DeactivatedVisibility : OldDeactivatedVisibility
373 Перебор — for (const TWeakObjectPtr<UCommonActivatableWidget>& VisibilityBoundWidget : VisibilityBoundWidgets)
375   Если (VisibilityBoundWidget.IsValid())
377     Если (bAllActive)
379       Если (!VisibilityBoundWidget->IsActivated())
381         Вызывает SetVisibility(OldDeactivatedVisibility)
382         Завершает вызов без значения
385     Иначе
387       Если (VisibilityBoundWidget->IsActivated())
389         Вызывает SetVisibility(ActivatedBindVisibility)
390         Завершает вызов без значения
396 Вызывает SetVisibility(bAllActive ? ActivatedBindVisibility : OldDeactivatedVisibility)
```

<a id="sym-598646"></a>

## UCommonActivatableWidget::Reset

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidget.cpp, строка 399 · function

```
void UCommonActivatableWidget::Reset()
```

AST · строки 399–405

```
401 Записывает в bIsActive значение false
403 Вызывает BP_OnWidgetActivated.Clear()
404 Вызывает BP_OnWidgetDeactivated.Clear()
```

<a id="sym-598647"></a>

## UCommonActivatableWidgetSwitcher::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidgetSwitcher.cpp, строка 10 · function

```
void UCommonActivatableWidgetSwitcher::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 10–15

```
12 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
14 Вызывает UnbindOwningActivatableWidget()
```

<a id="sym-598648"></a>

## UCommonActivatableWidgetSwitcher::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidgetSwitcher.cpp, строка 17 · function

```
void UCommonActivatableWidgetSwitcher::OnWidgetRebuilt()
```

AST · строки 17–22

```
19 Вызывает Super::OnWidgetRebuilt()
21 Вызывает BindOwningActivatableWidget()
```

<a id="sym-598649"></a>

## UCommonActivatableWidgetSwitcher::HandleOutgoingWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidgetSwitcher.cpp, строка 24 · function

```
void UCommonActivatableWidgetSwitcher::HandleOutgoingWidget()
```

Передаёт управление DeactivateActiveWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает DeactivateActiveWidget()
```

<a id="sym-598650"></a>

## UCommonActivatableWidgetSwitcher::HandleSlateActiveIndexChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidgetSwitcher.cpp, строка 29 · function

```
void UCommonActivatableWidgetSwitcher::HandleSlateActiveIndexChanged(int32 ActiveIndex)
```

AST · строки 29–39

```
31 Вызывает Super::HandleSlateActiveIndexChanged(ActiveIndex)
33 Если (!WeakOwningActivatableWidget.IsSet())
35   Вызывает BindOwningActivatableWidget()
38 Вызывает AttemptToActivateActiveWidget()
```

<a id="sym-598651"></a>

## UCommonActivatableWidgetSwitcher::HandleOwningWidgetActivationChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidgetSwitcher.cpp, строка 41 · function

```
void UCommonActivatableWidgetSwitcher::HandleOwningWidgetActivationChanged(const bool bIsActivated)
```

AST · строки 41–51

```
43 Если (bIsActivated)
45   Вызывает AttemptToActivateActiveWidget()
47 Иначе
49   Вызывает DeactivateActiveWidget()
```

<a id="sym-598652"></a>

## UCommonActivatableWidgetSwitcher::AttemptToActivateActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidgetSwitcher.cpp, строка 53 · function

```
void UCommonActivatableWidgetSwitcher::AttemptToActivateActiveWidget()
```

AST · строки 53–65

```
55 Если (UCommonActivatableWidget* ActivatableWidget = Cast<UCommonActivatableWidget>(GetActiveWidget()))
57   Объявляет — const UCommonActivatableWidget* OwningActivatableWidget = GetOwningActivatableWidget();
60   Если (OwningActivatableWidget == nullptr || OwningActivatableWidget->IsActivated())
62     Вызывает ActivatableWidget->ActivateWidget()
```

<a id="sym-598653"></a>

## UCommonActivatableWidgetSwitcher::DeactivateActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidgetSwitcher.cpp, строка 67 · function

```
void UCommonActivatableWidgetSwitcher::DeactivateActiveWidget()
```

AST · строки 67–78

```
69 Если (UCommonActivatableWidget* ActivatableWidget = Cast<UCommonActivatableWidget>(GetActiveWidget()))
71   Вызывает ActivatableWidget->DeactivateWidget()
73   Если (bClearFocusRestorationTargetOfDeactivatedWidgets)
75     Вызывает ActivatableWidget->ClearFocusRestorationTarget()
```

<a id="sym-598654"></a>

## UCommonActivatableWidgetSwitcher::BindOwningActivatableWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidgetSwitcher.cpp, строка 80 · function

```
void UCommonActivatableWidgetSwitcher::BindOwningActivatableWidget()
```

AST · строки 80–98

```
82 Объявляет — UCommonActivatableWidget* OwningActivatableWidget = CommonUIUtils::GetOwningUserWidget<UCommonActivatableWidget>(this);
84 Если (GetOwningActivatableWidget() != OwningActivatableWidget)
86   Вызывает UnbindOwningActivatableWidget()
88   Если (OwningActivatableWidget)
90     Вызывает OwningActivatableWidget->OnActivated().AddUObject(this, &UCommonActivatableWidgetSwitcher::HandleOwningWidgetActivationChanged, true)
91     Вызывает OwningActivatableWidget->OnDeactivated().AddUObject(this, &UCommonActivatableWidgetSwitcher::HandleOwningWidgetActivationChanged, false)
93     Вызывает HandleOwningWidgetActivationChanged(OwningActivatableWidget->IsActivated())
97 Записывает в WeakOwningActivatableWidget значение OwningActivatableWidget
```

<a id="sym-598655"></a>

## UCommonActivatableWidgetSwitcher::UnbindOwningActivatableWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidgetSwitcher.cpp, строка 100 · function

```
void UCommonActivatableWidgetSwitcher::UnbindOwningActivatableWidget()
```

AST · строки 100–109

```
102 Если (UCommonActivatableWidget* OwningActivatableWidget = GetOwningActivatableWidget())
104   Вызывает OwningActivatableWidget->OnActivated().RemoveAll(this)
105   Вызывает OwningActivatableWidget->OnDeactivated().RemoveAll(this)
108 Вызывает WeakOwningActivatableWidget.Reset()
```

<a id="sym-598656"></a>

## UCommonActivatableWidgetSwitcher::GetOwningActivatableWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonActivatableWidgetSwitcher.cpp, строка 111 · function

```
UCommonActivatableWidget * UCommonActivatableWidgetSwitcher::GetOwningActivatableWidget() const
```

AST · строки 111–114

```
113 Возвращает WeakOwningActivatableWidget.IsSet() ? WeakOwningActivatableWidget.GetValue().Get() : nullptr
```

<a id="sym-598657"></a>

## UCommonAnimatedSwitcher::UCommonAnimatedSwitcher

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 12 · function

```
UCommonAnimatedSwitcher::UCommonAnimatedSwitcher(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–19

```
13 Инициализирует — : Super(ObjectInitializer) , TransitionType(ECommonSwitcherTransition::FadeOnly) , TransitionCurveType(ETransitionCurve::CubicInOut) , TransitionDuration(0.4f)
17 Пустое тело функции.
```

<a id="sym-598658"></a>

## UCommonAnimatedSwitcher::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 21 · function

```
void UCommonAnimatedSwitcher::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 21–30

```
23 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
25 Записывает в bSetOnce значение false
27 Вызывает MyOverlay.Reset()
28 Вызывает MyInputGuard.Reset()
29 Вызывает MyAnimatedSwitcher.Reset()
```

<a id="sym-598659"></a>

## UCommonAnimatedSwitcher::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 33 · function

```
const FText UCommonAnimatedSwitcher::GetPaletteCategory()
```

AST · строки 33–36

```
35 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-598660"></a>

## UCommonAnimatedSwitcher::SetActiveWidgetIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 39 · function

```
void UCommonAnimatedSwitcher::SetActiveWidgetIndex(int32 Index)
```

Передаёт управление SetActiveWidgetIndex_Internal с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает SetActiveWidgetIndex_Internal(Index)
```

<a id="sym-598661"></a>

## UCommonAnimatedSwitcher::SetActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 44 · function

```
void UCommonAnimatedSwitcher::SetActiveWidget(UWidget * Widget)
```

AST · строки 44–48

```
46 Объявляет — const int32 ChildIndex = GetChildIndex(Widget);
47 Вызывает SetActiveWidgetIndex_Internal(ChildIndex)
```

<a id="sym-598662"></a>

## UCommonAnimatedSwitcher::ActivateNextWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 51 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UCommonAnimatedSwitcher::ActivateNextWidget(bool bCanWrap)
```

AST · строки 51–67

```
53 Если (Slots.Num() > 1)
55   Если (ActiveWidgetIndex == Slots.Num() - 1)
57     Если (bCanWrap)
59       Вызывает SetActiveWidgetIndex(0)
62   Иначе
64     Вызывает SetActiveWidgetIndex(ActiveWidgetIndex + 1)
```

<a id="sym-598663"></a>

## UCommonAnimatedSwitcher::ActivatePreviousWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 69 · function

```
void UCommonAnimatedSwitcher::ActivatePreviousWidget(bool bCanWrap)
```

AST · строки 69–85

```
71 Если (Slots.Num() > 1)
73   Если (ActiveWidgetIndex == 0)
75     Если (bCanWrap)
77       Вызывает SetActiveWidgetIndex(Slots.Num() - 1)
80   Иначе
82     Вызывает SetActiveWidgetIndex(ActiveWidgetIndex - 1)
```

<a id="sym-598664"></a>

## UCommonAnimatedSwitcher::HasWidgets

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 87 · function

```
bool UCommonAnimatedSwitcher::HasWidgets() const
```

AST · строки 87–90

```
89 Возвращает Slots.Num() > 0
```

<a id="sym-598665"></a>

## UCommonAnimatedSwitcher::SetDisableTransitionAnimation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 92 · function

```
void UCommonAnimatedSwitcher::SetDisableTransitionAnimation(bool bDisableAnimation)
```

Выполняет присваивание bInstantTransition из bDisableAnimation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в bInstantTransition значение bDisableAnimation
```

<a id="sym-598666"></a>

## UCommonAnimatedSwitcher::IsCurrentlySwitching

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 97 · function

```
bool UCommonAnimatedSwitcher::IsCurrentlySwitching() const
```

AST · строки 97–100

```
99 Возвращает bCurrentlySwitching
```

<a id="sym-598667"></a>

## UCommonAnimatedSwitcher::HandleSlateActiveIndexChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 102 · function

```
void UCommonAnimatedSwitcher::HandleSlateActiveIndexChanged(int32 ActiveIndex)
```

AST · строки 102–109

```
104 Если (Slots.IsValidIndex(ActiveWidgetIndex))
106   Вызывает OnActiveWidgetIndexChanged.Broadcast(GetWidgetAtIndex(ActiveWidgetIndex), ActiveWidgetIndex)
107   Вызывает OnActiveWidgetIndexChangedBP.Broadcast(GetWidgetAtIndex(ActiveWidgetIndex), ActiveWidgetIndex)
```

<a id="sym-598668"></a>

## UCommonAnimatedSwitcher::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 112 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedRef<SWidget> UCommonAnimatedSwitcher::RebuildWidget()
```

AST с фрагментами · строки 112–144

```
114 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyWidgetSwitcher = MyAnimatedSwitcher = SNew(SCommonAnimatedSwitcher) .InitialIndex(ActiveWidgetIndex) .TransitionCurveType(TransitionCurveType) .TransitionDuration(TransitionDuration) .TransitionType(TransitionType) .TransitionFallbackStrategy(TransitionFallbackStrategy) .OnActiveIndexChanged_UObject(this, &UCommonAnimatedSwitcher::HandleSlateActiveIndexChanged) .OnIsTransitioningChanged_UObject(this, &UCommonAnimatedSwitcher::HandleSlateIsTransitioningChanged);
123 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for (UPanelSlot* CurrentSlot : Slots)
127 Если (UWidgetSwitcherSlot* TypedSlot = Cast<UWidgetSwitcherSlot>(CurrentSlot))
129   Записывает в TypedSlot->Parent значение this
130   Вызывает TypedSlot->BuildSlot(MyWidgetSwitcher.ToSharedRef())
134 Возвращает SAssignNew(MyOverlay, SOverlay) + SOverlay::Slot() [ MyAnimatedSwitcher.ToSharedRef() ] + SOverlay::Slot() [ SAssignNew(MyInputGuard, SSpacer) .Visibility(EVisibility::Collapsed) ]
```

<a id="sym-598669"></a>

## UCommonAnimatedSwitcher::HandleSlateIsTransitioningChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 146 · function

```
void UCommonAnimatedSwitcher::HandleSlateIsTransitioningChanged(bool bIsTransitioning)
```

AST · строки 146–152

```
149 Вызывает MyInputGuard->SetVisibility(bIsTransitioning ? EVisibility::Visible : EVisibility::Collapsed)
151 Вызывает OnTransitioningChanged.Broadcast(bIsTransitioning)
```

<a id="sym-598670"></a>

## UCommonAnimatedSwitcher::SetActiveWidgetIndex_Internal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 154 · function

```
void UCommonAnimatedSwitcher::SetActiveWidgetIndex_Internal(int32 Index)
```

AST с фрагментами · строки 154–195

```
156 Ветка препроцессора — #if WITH_EDITOR
157   Если (IsDesignTime())
159     Вызывает Super::SetActiveWidgetIndex(Index)
160     Завершает вызов без значения
164 Объявляет — TGuardValue<bool> bCurrentlySwitchingGuard(bCurrentlySwitching, true);
165 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Index >= 0 && Index < Slots.Num() && (Index != ActiveWidgetIndex || !bSetOnce))
168 Вызывает HandleOutgoingWidget()
171 Объявляет — const bool bIsSettingInitialIndex = !bSetOnce && (!MyAnimatedSwitcher.IsValid() || Index == MyAnimatedSwitcher->GetActiveWidgetIndex());
174 Если (ActiveWidgetIndex != Index)
176   Записывает в ActiveWidgetIndex значение Index
177   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::ActiveWidgetIndex)
180 Если (MyAnimatedSwitcher.IsValid())
183   Объявляет — int32 SafeIndex = FMath::Clamp(ActiveWidgetIndex, 0, FMath::Max(0, Slots.Num() - 1));
184   Вызывает MyAnimatedSwitcher->TransitionToIndex(SafeIndex, bInstantTransition)
187 Если (bIsSettingInitialIndex)
189   Вызывает HandleSlateActiveIndexChanged(ActiveWidgetIndex)
191 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bSetOnce = true;
```

<a id="sym-598671"></a>

## UCommonAnimatedSwitcher::IsTransitionPlaying

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 197 · function

```
bool UCommonAnimatedSwitcher::IsTransitionPlaying() const
```

AST · строки 197–207

```
199 Если (MyAnimatedSwitcher.IsValid())
201   Возвращает MyAnimatedSwitcher->IsTransitionPlaying()
203 Иначе
205   Возвращает false
```

<a id="sym-598672"></a>

## UCommonAnimatedSwitcher::GetPendingActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 209 · function

```
UWidget * UCommonAnimatedSwitcher::GetPendingActiveWidget() const
```

AST · строки 209–221

```
211 Если (MyAnimatedSwitcher.IsValid())
213   Объявляет — const int32 PendingIndex = GetPendingActiveWidgetIndex();
214   Если (PendingIndex >= 0)
216     Возвращает GetWidgetAtIndex(PendingIndex)
220 Возвращает nullptr
```

<a id="sym-598673"></a>

## UCommonAnimatedSwitcher::GetPendingActiveWidgetIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonAnimatedSwitcher.cpp, строка 223 · function

```
int32 UCommonAnimatedSwitcher::GetPendingActiveWidgetIndex() const
```

AST · строки 223–230

```
225 Если (MyAnimatedSwitcher.IsValid())
227   Возвращает MyAnimatedSwitcher->GetPendingActiveWidgetIndex()
229 Возвращает INDEX_NONE
```

<a id="sym-598674"></a>

## UCommonBorderStyle::UCommonBorderStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonBorder.cpp, строка 15 · function

```
UCommonBorderStyle::UCommonBorderStyle()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-598675"></a>

## UCommonBorderStyle::GetBackgroundBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonBorder.cpp, строка 19 · function

```
void UCommonBorderStyle::GetBackgroundBrush(FSlateBrush & Brush) const
```

Выполняет присваивание Brush из Background. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в Brush значение Background
```

<a id="sym-598676"></a>

## UCommonBorder::UCommonBorder

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonBorder.cpp, строка 24 · function

```
UCommonBorder::UCommonBorder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–32

```
25 Инициализирует — : Super(ObjectInitializer) , bReducePaddingBySafezone(false) , MinimumPadding(0)
29 Записывает в Background.DrawAs значение ESlateBrushDrawType::NoDrawType
31 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-598677"></a>

## UCommonBorder::PostLoad

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonBorder.cpp, строка 34 · function

```
void UCommonBorder::PostLoad()
```

AST · строки 34–53

```
36 Вызывает Super::PostLoad()
38 Ветка препроцессора — #if WITH_EDITOR
40   Если (!Style && !bStyleNoLongerNeedsConversion && !IsRunningDedicatedServer())
42     Объявляет — UCommonBorder* CDO = Cast<UCommonBorder>(GetClass()->GetDefaultObject());
43     Если (Background == CDO->Background)
45       Объявляет — UCommonUIEditorSettings& Settings = ICommonUIModule::GetEditorSettings();
46       Вызывает Settings.ConditionalPostLoad()
47       Записывает в Style значение Settings.GetTemplateBorderStyle()
51   Записывает в bStyleNoLongerNeedsConversion значение true
```

<a id="sym-598678"></a>

## UCommonBorder::SetStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonBorder.cpp, строка 55 · function

```
void UCommonBorder::SetStyle(TSubclassOf<UCommonBorderStyle> InStyle)
```

AST · строки 55–64

```
57 Записывает в Style значение InStyle
59 Если (MyBorder.IsValid())
62   Вызывает SynchronizeProperties()
```

<a id="sym-598679"></a>

## UCommonBorder::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonBorder.cpp, строка 66 · function

```
void UCommonBorder::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 66–74

```
68 Если (bReducePaddingBySafezone)
70   Вызывает FCoreDelegates::OnSafeFrameChangedEvent.RemoveAll(this)
73 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
```

<a id="sym-598680"></a>

## UCommonBorder::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonBorder.cpp, строка 77 · function

```
TSharedRef<SWidget> UCommonBorder::RebuildWidget()
```

AST · строки 77–89

```
79 Если (bReducePaddingBySafezone)
81   Вызывает FCoreDelegates::OnSafeFrameChangedEvent.AddUObject(this, &UCommonBorder::SafeAreaUpdated)
82   Ветка препроцессора — #if WITH_EDITOR
83     Вызывает FSlateApplication::Get().OnDebugSafeZoneChanged.AddUObject(this, &UCommonBorder::DebugSafeAreaUpdated)
88 Возвращает Super::RebuildWidget()
```

<a id="sym-598681"></a>

## UCommonBorder::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonBorder.cpp, строка 91 · function

```
void UCommonBorder::SynchronizeProperties()
```

AST · строки 91–102

```
93 Если (const UCommonBorderStyle* BorderStyle = GetStyleCDO())
96   Записывает в Background значение BorderStyle->Background
99 Вызывает Super::SynchronizeProperties()
101 Вызывает SafeAreaUpdated()
```

<a id="sym-598682"></a>

## UCommonBorder::SafeAreaUpdated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonBorder.cpp, строка 104 · function

```
void UCommonBorder::SafeAreaUpdated()
```

AST с фрагментами · строки 104–139

```
106 Объявляет — FMargin SafeMargin;
107 Если (bReducePaddingBySafezone && MyBorder.IsValid())
109   Ветка препроцессора — #if WITH_EDITOR
110     Если (DesignerSize.IsSet() && !DesignerSize.GetValue().IsZero())
112       Вызывает FSlateApplication::Get().GetSafeZoneSize(SafeMargin, DesignerSize.GetValue())
114     Фрагмент с неоднозначным синтаксисом — else
119   Объявляет — TSharedPtr<SViewport> GameViewport = FSlateApplication::Get().GetGameViewport();
120   Если (GameViewport.IsValid())
122     Объявляет — TSharedPtr<ISlateViewport> ViewportInterface = GameViewport->GetViewportInterface().Pin();
123     Если (ViewportInterface.IsValid())
125       Объявляет — const FIntPoint ViewportSize = ViewportInterface->GetSize();
126       Вызывает FSlateApplication::Get().GetSafeZoneSize(SafeMargin, ViewportSize)
131   Объявляет — FMargin NewMargin;
132   Записывает в NewMargin.Left значение FMath::Max(MinimumPadding.Left, GetPadding().Left - SafeMargin.Left)
133   Записывает в NewMargin.Right значение FMath::Max(MinimumPadding.Right, GetPadding().Right - SafeMargin.Right)
134   Записывает в NewMargin.Top значение FMath::Max(MinimumPadding.Top, GetPadding().Top - SafeMargin.Top)
135   Записывает в NewMargin.Bottom значение FMath::Max(MinimumPadding.Bottom, GetPadding().Bottom - SafeMargin.Bottom)
137   Вызывает MyBorder->SetPadding(NewMargin)
```

<a id="sym-598683"></a>

## UCommonBorder::OnCreationFromPalette

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonBorder.cpp, строка 142 · function

```
void UCommonBorder::OnCreationFromPalette()
```

AST · строки 142–150

```
144 Записывает в bStyleNoLongerNeedsConversion значение true
145 Если (!Style)
147   Записывает в Style значение ICommonUIModule::GetEditorSettings().GetTemplateBorderStyle()
149 Вызывает Super::OnCreationFromPalette()
```

<a id="sym-598684"></a>

## UCommonBorder::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonBorder.cpp, строка 152 · function

```
const FText UCommonBorder::GetPaletteCategory()
```

AST · строки 152–155

```
154 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-598685"></a>

## UCommonBorder::OnDesignerChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonBorder.cpp, строка 157 · function

```
void UCommonBorder::OnDesignerChanged(const FDesignerChangedEventArgs & EventArgs)
```

AST · строки 157–169

```
159 Если (EventArgs.bScreenPreview)
161   Записывает в DesignerSize значение EventArgs.Size
163 Иначе
165   Записывает в DesignerSize значение FVector2D(0, 0)
168 Вызывает SafeAreaUpdated()
```

<a id="sym-598686"></a>

## UCommonBorder::GetStyleCDO

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonBorder.cpp, строка 173 · function

```
const UCommonBorderStyle * UCommonBorder::GetStyleCDO() const
```

AST · строки 173–183

```
175 Если (Style)
177   Если (const UCommonBorderStyle* BorderStyle = Cast<UCommonBorderStyle>(Style->GetDefaultObject(false)))
179     Возвращает BorderStyle
182 Возвращает nullptr
```

<a id="sym-598687"></a>

## UCommonButtonStyle::NeedsLoadForServer

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 56 · function

```
bool UCommonButtonStyle::NeedsLoadForServer() const
```

AST · строки 56–59

```
58 Возвращает GetDefault<UUserInterfaceSettings>()->bLoadWidgetsOnDedicatedServer
```

<a id="sym-598688"></a>

## UCommonButtonStyle::GetButtonPadding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 61 · function

```
void UCommonButtonStyle::GetButtonPadding(FMargin & OutButtonPadding) const
```

Выполняет присваивание OutButtonPadding из ButtonPadding. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в OutButtonPadding значение ButtonPadding
```

<a id="sym-598689"></a>

## UCommonButtonStyle::GetCustomPadding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 66 · function

```
void UCommonButtonStyle::GetCustomPadding(FMargin & OutCustomPadding) const
```

Выполняет присваивание OutCustomPadding из CustomPadding. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в OutCustomPadding значение CustomPadding
```

<a id="sym-598690"></a>

## UCommonButtonStyle::GetNormalTextStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 71 · function

```
UCommonTextStyle * UCommonButtonStyle::GetNormalTextStyle() const
```

AST · строки 71–81

```
73 Если (NormalTextStyle)
75   Если (UCommonTextStyle* TextStyle = Cast<UCommonTextStyle>(NormalTextStyle->GetDefaultObject(false)))
77     Возвращает TextStyle
80 Возвращает nullptr
```

<a id="sym-598691"></a>

## UCommonButtonStyle::GetNormalHoveredTextStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 83 · function

```
UCommonTextStyle * UCommonButtonStyle::GetNormalHoveredTextStyle() const
```

AST · строки 83–93

```
85 Если (NormalHoveredTextStyle)
87   Если (UCommonTextStyle* TextStyle = Cast<UCommonTextStyle>(NormalHoveredTextStyle->GetDefaultObject(false)))
89     Возвращает TextStyle
92 Возвращает nullptr
```

<a id="sym-598692"></a>

## UCommonButtonStyle::GetSelectedTextStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 95 · function

```
UCommonTextStyle * UCommonButtonStyle::GetSelectedTextStyle() const
```

AST · строки 95–105

```
97 Если (SelectedTextStyle)
99   Если (UCommonTextStyle* TextStyle = Cast<UCommonTextStyle>(SelectedTextStyle->GetDefaultObject(false)))
101     Возвращает TextStyle
104 Возвращает nullptr
```

<a id="sym-598693"></a>

## UCommonButtonStyle::GetSelectedHoveredTextStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 107 · function

```
UCommonTextStyle * UCommonButtonStyle::GetSelectedHoveredTextStyle() const
```

AST · строки 107–117

```
109 Если (SelectedHoveredTextStyle)
111   Если (UCommonTextStyle* TextStyle = Cast<UCommonTextStyle>(SelectedHoveredTextStyle->GetDefaultObject(false)))
113     Возвращает TextStyle
116 Возвращает nullptr
```

<a id="sym-598694"></a>

## UCommonButtonStyle::GetDisabledTextStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 119 · function

```
UCommonTextStyle * UCommonButtonStyle::GetDisabledTextStyle() const
```

AST · строки 119–129

```
121 Если (DisabledTextStyle)
123   Если (UCommonTextStyle* TextStyle = Cast<UCommonTextStyle>(DisabledTextStyle->GetDefaultObject(false)))
125     Возвращает TextStyle
128 Возвращает nullptr
```

<a id="sym-598695"></a>

## UCommonButtonStyle::GetMaterialBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 131 · function

```
void UCommonButtonStyle::GetMaterialBrush(FSlateBrush & Brush) const
```

Выполняет присваивание Brush из SingleMaterialBrush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–134

```
133 Записывает в Brush значение SingleMaterialBrush
```

<a id="sym-598696"></a>

## UCommonButtonStyle::GetNormalBaseBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 136 · function

```
void UCommonButtonStyle::GetNormalBaseBrush(FSlateBrush & Brush) const
```

Выполняет присваивание Brush из NormalBase. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в Brush значение NormalBase
```

<a id="sym-598697"></a>

## UCommonButtonStyle::GetNormalHoveredBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 141 · function

```
void UCommonButtonStyle::GetNormalHoveredBrush(FSlateBrush & Brush) const
```

Выполняет присваивание Brush из NormalHovered. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в Brush значение NormalHovered
```

<a id="sym-598698"></a>

## UCommonButtonStyle::GetNormalPressedBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 146 · function

```
void UCommonButtonStyle::GetNormalPressedBrush(FSlateBrush & Brush) const
```

Выполняет присваивание Brush из NormalPressed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в Brush значение NormalPressed
```

<a id="sym-598699"></a>

## UCommonButtonStyle::GetSelectedBaseBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 151 · function

```
void UCommonButtonStyle::GetSelectedBaseBrush(FSlateBrush & Brush) const
```

Выполняет присваивание Brush из SelectedBase. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–154

```
153 Записывает в Brush значение SelectedBase
```

<a id="sym-598700"></a>

## UCommonButtonStyle::GetSelectedHoveredBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 156 · function

```
void UCommonButtonStyle::GetSelectedHoveredBrush(FSlateBrush & Brush) const
```

Выполняет присваивание Brush из SelectedHovered. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–159

```
158 Записывает в Brush значение SelectedHovered
```

<a id="sym-598701"></a>

## UCommonButtonStyle::GetSelectedPressedBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 161 · function

```
void UCommonButtonStyle::GetSelectedPressedBrush(FSlateBrush & Brush) const
```

Выполняет присваивание Brush из SelectedPressed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–164

```
163 Записывает в Brush значение SelectedPressed
```

<a id="sym-598702"></a>

## UCommonButtonStyle::GetDisabledBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 166 · function

```
void UCommonButtonStyle::GetDisabledBrush(FSlateBrush & Brush) const
```

Выполняет присваивание Brush из Disabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–169

```
168 Записывает в Brush значение Disabled
```

<a id="sym-598703"></a>

## UCommonButtonInternalBase::UCommonButtonInternalBase

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 181 · function

```
UCommonButtonInternalBase::UCommonButtonInternalBase(const FObjectInitializer & Initializer)
```

AST · строки 181–192

```
182 Инициализирует — : Super(Initializer) , bButtonEnabled(true) , bInteractionEnabled(true)
186 Если (bUseTransparentButtonStyleAsDefault)
189   Объявляет — static const FButtonStyle* TransparentButtonStyle = new FButtonStyle(FUMGCoreStyle::Get().GetWidgetStyle<FButtonStyle>("NoBorder"));
190   Вызывает SetStyle(*TransparentButtonStyle)
```

<a id="sym-598704"></a>

## UCommonButtonInternalBase::SetButtonEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 194 · function

```
void UCommonButtonInternalBase::SetButtonEnabled(bool bInIsButtonEnabled)
```

AST · строки 194–201

```
196 Записывает в bButtonEnabled значение bInIsButtonEnabled
197 Если (MyCommonButton.IsValid())
199   Вызывает MyCommonButton->SetIsButtonEnabled(bInIsButtonEnabled)
```

<a id="sym-598705"></a>

## UCommonButtonInternalBase::SetButtonFocusable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 203 · function

```
void UCommonButtonInternalBase::SetButtonFocusable(bool bInIsButtonFocusable)
```

AST · строки 203–210

```
205 Вызывает InitIsFocusable(bInIsButtonFocusable)
206 Если (MyCommonButton.IsValid())
208   Вызывает MyCommonButton->SetIsButtonFocusable(bInIsButtonFocusable)
```

<a id="sym-598706"></a>

## UCommonButtonInternalBase::SetInteractionEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 212 · function

```
void UCommonButtonInternalBase::SetInteractionEnabled(bool bInIsInteractionEnabled)
```

AST · строки 212–224

```
214 Если (bInteractionEnabled == bInIsInteractionEnabled)
216   Завершает вызов без значения
219 Записывает в bInteractionEnabled значение bInIsInteractionEnabled
220 Если (MyCommonButton.IsValid())
222   Вызывает MyCommonButton->SetIsInteractionEnabled(bInIsInteractionEnabled)
```

<a id="sym-598707"></a>

## UCommonButtonInternalBase::IsHovered

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 226 · function

```
bool UCommonButtonInternalBase::IsHovered() const
```

AST · строки 226–233

```
228 Если (MyCommonButton.IsValid())
230   Возвращает MyCommonButton->IsHovered()
232 Возвращает false
```

<a id="sym-598708"></a>

## UCommonButtonInternalBase::IsPressed

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 235 · function

```
bool UCommonButtonInternalBase::IsPressed() const
```

AST · строки 235–242

```
237 Если (MyCommonButton.IsValid())
239   Возвращает MyCommonButton->IsPressed()
241 Возвращает false
```

<a id="sym-598709"></a>

## UCommonButtonInternalBase::SetMinDesiredHeight

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 244 · function

```
void UCommonButtonInternalBase::SetMinDesiredHeight(int32 InMinHeight)
```

AST · строки 244–251

```
246 Записывает в MinHeight значение InMinHeight
247 Если (MyBox.IsValid())
249   Вызывает MyBox->SetMinDesiredHeight(InMinHeight)
```

<a id="sym-598710"></a>

## UCommonButtonInternalBase::SetMinDesiredWidth

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 253 · function

```
void UCommonButtonInternalBase::SetMinDesiredWidth(int32 InMinWidth)
```

AST · строки 253–260

```
255 Записывает в MinWidth значение InMinWidth
256 Если (MyBox.IsValid())
258   Вызывает MyBox->SetMinDesiredWidth(InMinWidth)
```

<a id="sym-598711"></a>

## UCommonButtonInternalBase::SetMaxDesiredHeight

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 262 · function

```
void UCommonButtonInternalBase::SetMaxDesiredHeight(int32 InMaxHeight)
```

AST · строки 262–269

```
264 Записывает в MaxHeight значение InMaxHeight
265 Если (MyBox.IsValid())
267   Вызывает MyBox->SetMaxDesiredHeight(InMaxHeight > 0 ? InMaxHeight : FOptionalSize())
```

<a id="sym-598712"></a>

## UCommonButtonInternalBase::SetMaxDesiredWidth

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 271 · function

```
void UCommonButtonInternalBase::SetMaxDesiredWidth(int32 InMaxWidth)
```

AST · строки 271–278

```
273 Записывает в MaxWidth значение InMaxWidth
274 Если (MyBox.IsValid())
276   Вызывает MyBox->SetMaxDesiredWidth(InMaxWidth > 0 ? InMaxWidth : FOptionalSize())
```

<a id="sym-598713"></a>

## UCommonButtonInternalBase::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 280 · function

```
TSharedRef<SWidget> UCommonButtonInternalBase::RebuildWidget()
```

AST · строки 280–318

```
282 Записывает в MyButton значение MyCommonButton = SNew(SCommonButton) .OnClicked(BIND_UOBJECT_DELEGATE(FOnClicked, SlateHandleClickedOverride)) .OnDoubleClicked(BIND_UOBJECT_DELEGATE(FOnClicked, SlateHandleDoubleClicked)) .OnPressed(BIND_UOBJECT_DELEGATE(FSimpleDelegate, SlateHandlePressedOverride)) .OnReleased(BIND_UOBJECT_DELEGATE(FSimpleDelegate, SlateHandleReleasedOverride)) .OnSlateButtonDragDetected(BIND_UOBJECT_DELEGATE(FOnDragDetected, SlateHandleDragDetectedOverride)) .OnSlateButtonDragEnter(BIND_UOBJECT_DELEGATE(FOnDragEnter, SlateHandleDragEnterOverride)) .OnSlateButtonDragLeave(BIND_UOBJECT_DELEGATE(FOnDragLeave, SlateHandleDragLeaveOverride)) .OnSlateButtonDragOver(BIND_UOBJECT_DELEGATE(FOnDragOver, SlateHandleDragOverOverride)) .OnSlateButtonDrop(BIND_UOBJECT_DELEGATE(FOnDrop, SlateHandleDrop)) .ButtonStyle(&GetStyle()) .ClickMethod(GetClickMethod()) .TouchMethod(GetTouchMethod()) .IsFocusable(GetIsFocusable()) .IsButtonEnabled(bButtonEnabled) .IsInteractionEnabled(bInteractionEnabled) .OnReceivedFocus(BIND_UOBJECT_DELEGATE(FSimpleDelegate, SlateHandleOnReceivedFocus)) .OnLostFocus(BIND_UOBJECT_DELEGATE(FSimpleDelegate, SlateHandleOnLostFocus))
301 Записывает в MyBox значение SNew(SBox) .MinDesiredWidth(MinWidth) .MinDesiredHeight(MinHeight) .MaxDesiredWidth(MaxWidth > 0 ? MaxWidth : FOptionalSize()) .MaxDesiredHeight(MaxHeight > 0 ? MaxHeight : FOptionalSize()) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ MyCommonButton.ToSharedRef() ]
312 Если (GetChildrenCount() > 0)
314   Вызывает Cast<UButtonSlot>(GetContentSlot())->BuildSlot(MyCommonButton.ToSharedRef())
317 Возвращает MyBox.ToSharedRef()
```

<a id="sym-598714"></a>

## UCommonButtonInternalBase::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 320 · function

```
void UCommonButtonInternalBase::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 320–325

```
322 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
323 Вызывает MyCommonButton.Reset()
324 Вызывает MyBox.Reset()
```

<a id="sym-598715"></a>

## UCommonButtonInternalBase::SlateHandleClickedOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 327 · function

```
FReply UCommonButtonInternalBase::SlateHandleClickedOverride()
```

Возвращает результат Super::SlateHandleClicked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает Super::SlateHandleClicked()
```

<a id="sym-598716"></a>

## UCommonButtonInternalBase::SlateHandlePressedOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 332 · function

```
void UCommonButtonInternalBase::SlateHandlePressedOverride()
```

Передаёт управление Super::SlateHandlePressed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает Super::SlateHandlePressed()
```

<a id="sym-598717"></a>

## UCommonButtonInternalBase::SlateHandleReleasedOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 337 · function

```
void UCommonButtonInternalBase::SlateHandleReleasedOverride()
```

Передаёт управление Super::SlateHandleReleased без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает Super::SlateHandleReleased()
```

<a id="sym-598718"></a>

## UCommonButtonInternalBase::SlateHandleDoubleClicked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 342 · function

```
FReply UCommonButtonInternalBase::SlateHandleDoubleClicked()
```

AST · строки 342–357

```
344 Объявляет — FReply Reply = FReply::Unhandled();
345 Если (HandleDoubleClicked.IsBound())
347   Записывает в Reply значение HandleDoubleClicked.Execute()
350 Если (OnDoubleClicked.IsBound())
352   Вызывает OnDoubleClicked.Broadcast()
353   Записывает в Reply значение FReply::Handled()
356 Возвращает Reply
```

<a id="sym-598719"></a>

## UCommonButtonInternalBase::SlateHandleDragDetectedOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 362 · function

```
FReply UCommonButtonInternalBase::SlateHandleDragDetectedOverride(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

AST · строки 362–369

```
364 Если (OnButtonDragDetected.IsBound())
366   Возвращает OnButtonDragDetected.Execute(MyGeometry, PointerEvent)
368 Возвращает FReply::Unhandled()
```

<a id="sym-598720"></a>

## UCommonButtonInternalBase::SlateHandleDragEnterOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 371 · function

```
void UCommonButtonInternalBase::SlateHandleDragEnterOverride(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Передаёт управление OnButtonDragEnter.ExecuteIfBound с аргументами MyGeometry, DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает OnButtonDragEnter.ExecuteIfBound(MyGeometry, DragDropEvent)
```

<a id="sym-598721"></a>

## UCommonButtonInternalBase::SlateHandleDragLeaveOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 376 · function

```
void UCommonButtonInternalBase::SlateHandleDragLeaveOverride(const FDragDropEvent & DragDropEvent)
```

Передаёт управление OnButtonDragLeave.ExecuteIfBound с аргументами DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 376–379

```
378 Вызывает OnButtonDragLeave.ExecuteIfBound(DragDropEvent)
```

<a id="sym-598722"></a>

## UCommonButtonInternalBase::SlateHandleDragOverOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 381 · function

```
FReply UCommonButtonInternalBase::SlateHandleDragOverOverride(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 381–388

```
383 Если (OnButtonDragOver.IsBound())
385   Возвращает OnButtonDragOver.Execute(MyGeometry, DragDropEvent)
387 Возвращает FReply::Unhandled()
```

<a id="sym-598723"></a>

## UCommonButtonInternalBase::SlateHandleDropOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 390 · function

```
FReply UCommonButtonInternalBase::SlateHandleDropOverride(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 390–397

```
392 Если (OnButtonDrop.IsBound())
394   Возвращает OnButtonDrop.Execute(MyGeometry, DragDropEvent)
396 Возвращает FReply::Unhandled()
```

<a id="sym-598724"></a>

## UCommonButtonBase::UCommonButtonBase

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 404 · function

```
UCommonButtonBase::UCommonButtonBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 404–430

```
405 Инициализирует — : Super(ObjectInitializer) , MinWidth(0) , MinHeight(0) , MaxWidth(0) , MaxHeight(0) , bApplyAlphaOnDisable(true) , bLocked(false) , bSelectable(false) , bShouldSelectUponReceivingFocus(false) , bToggleable(false) , bTriggerClickedAfterSelection(false) , bDisplayInputActionWhenNotInteractable(true) , bShouldUseFallbackDefaultInputAction(true) , bRequiresHold(false) , bSimulateHoverOnTouchInput(true) , bSelected(false) , bButtonEnabled(true) , bInteractionEnabled(true) , bNavigateToNextWidgetOnDisable(false) , HoldTime(0.f) , HoldRollbackTime(0.f) , CurrentHoldTime(0.f) , CurrentHoldProgress(0.f)
429 Вызывает SetIsFocusable(true)
```

<a id="sym-598725"></a>

## UCommonButtonBase::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 432 · function

```
void UCommonButtonBase::OnWidgetRebuilt()
```

AST · строки 432–436

```
434 Вызывает Super::OnWidgetRebuilt()
435 Вызывает GetCachedWidget()->AddMetadata<FCommonButtonMetaData>(MakeShared<FCommonButtonMetaData>(*this))
```

<a id="sym-598726"></a>

## UCommonButtonBase::PostLoad

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 438 · function

```
void UCommonButtonBase::PostLoad()
```

AST · строки 438–452

```
440 Вызывает Super::PostLoad()
442 Ветка препроцессора — #if WITH_EDITOR
444   Если (!Style && !bStyleNoLongerNeedsConversion && !IsRunningDedicatedServer())
446     Объявляет — UCommonUIEditorSettings& Settings = ICommonUIModule::GetEditorSettings();
447     Вызывает Settings.ConditionalPostLoad()
448     Записывает в Style значение Settings.GetTemplateButtonStyle()
450   Записывает в bStyleNoLongerNeedsConversion значение true
```

<a id="sym-598727"></a>

## UCommonButtonBase::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 454 · function

```
void UCommonButtonBase::SynchronizeProperties()
```

AST · строки 454–460

```
456 Вызывает Super::SynchronizeProperties()
458 Вызывает RefreshDimensions()
459 Вызывает BuildStyles()
```

<a id="sym-598728"></a>

## UCommonButtonBase::OnCreationFromPalette

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 463 · function

```
void UCommonButtonBase::OnCreationFromPalette()
```

AST · строки 463–475

```
465 Записывает в bStyleNoLongerNeedsConversion значение true
466 Если (!Style)
468   Записывает в Style значение ICommonUIModule::GetEditorSettings().GetTemplateButtonStyle()
470 Если (!HoldData && ICommonInputModule::GetSettings().GetDefaultHoldData())
472   Записывает в HoldData значение ICommonInputModule::GetSettings().GetDefaultHoldData()
474 Вызывает Super::OnCreationFromPalette()
```

<a id="sym-598729"></a>

## UCommonButtonBase::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 477 · function

```
const FText UCommonButtonBase::GetPaletteCategory()
```

AST · строки 477–480

```
479 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-598730"></a>

## UCommonButtonBase::Initialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 483 · function

```
bool UCommonButtonBase::Initialize()
```

AST · строки 483–523

```
485 Объявляет — const bool bInitializedThisCall = Super::Initialize();
487 Если (bInitializedThisCall)
489   Объявляет — UCommonButtonInternalBase* RootButtonRaw = ConstructInternalButton();
491   Вызывает RootButtonRaw->SetClickMethod(ClickMethod)
492   Вызывает RootButtonRaw->SetTouchMethod(TouchMethod)
493   Вызывает RootButtonRaw->SetPressMethod(PressMethod)
495   Вызывает RootButtonRaw->SetButtonFocusable(GetDesiredFocusWidgetName().IsNone() && IsFocusable())
496   Вызывает RootButtonRaw->SetButtonEnabled(bButtonEnabled)
497   Вызывает RootButtonRaw->SetInteractionEnabled(bInteractionEnabled)
498   Записывает в RootButton значение RootButtonRaw
500   Если (WidgetTree->RootWidget)
502     Объявляет — UButtonSlot* NewSlot = Cast<UButtonSlot>(RootButtonRaw->AddChild(WidgetTree->RootWidget));
503     Вызывает NewSlot->SetPadding(FMargin())
504     Вызывает NewSlot->SetHorizontalAlignment(EHorizontalAlignment::HAlign_Fill)
505     Вызывает NewSlot->SetVerticalAlignment(EVerticalAlignment::VAlign_Fill)
506     Записывает в WidgetTree->RootWidget значение RootButtonRaw
508     Вызывает RootButton->OnClicked.AddUniqueDynamic(this, &UCommonButtonBase::HandleButtonClicked)
509     Вызывает RootButton->HandleDoubleClicked.BindUObject(this, &UCommonButtonBase::HandleButtonDoubleClicked)
510     Вызывает RootButton->OnReceivedFocus.BindUObject(this, &UCommonButtonBase::HandleFocusReceived)
511     Вызывает RootButton->OnLostFocus.BindUObject(this, &UCommonButtonBase::HandleFocusLost)
512     Вызывает RootButton->OnPressed.AddUniqueDynamic(this, &UCommonButtonBase::HandleButtonPressed)
513     Вызывает RootButton->OnReleased.AddUniqueDynamic(this, &UCommonButtonBase::HandleButtonReleased)
514     Вызывает RootButton->OnButtonDragDetected.BindUObject(this, &UCommonButtonBase::HandleButtonDragDetected)
515     Вызывает RootButton->OnButtonDragEnter.BindUObject(this, &UCommonButtonBase::HandleButtonDragEnter)
516     Вызывает RootButton->OnButtonDragLeave.BindUObject(this, &UCommonButtonBase::HandleButtonDragLeave)
517     Вызывает RootButton->OnButtonDragOver.BindUObject(this, &UCommonButtonBase::HandleButtonDragOver)
518     Вызывает RootButton->OnButtonDrop.BindUObject(this, &UCommonButtonBase::HandleButtonDrop)
522 Возвращает bInitializedThisCall
```

<a id="sym-598731"></a>

## UCommonButtonBase::ConstructInternalButton

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 525 · function

```
UCommonButtonInternalBase * UCommonButtonBase::ConstructInternalButton()
```

AST · строки 525–528

```
527 Возвращает WidgetTree->ConstructWidget<UCommonButtonInternalBase>(UCommonButtonInternalBase::StaticClass(), FName(TEXT("InternalRootButtonBase")))
```

<a id="sym-598732"></a>

## UCommonButtonBase::NativeConstruct

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 530 · function

```
void UCommonButtonBase::NativeConstruct()
```

AST · строки 530–542

```
532 Если (!HoldData && ICommonInputModule::GetSettings().GetDefaultHoldData())
534   Записывает в HoldData значение ICommonInputModule::GetSettings().GetDefaultHoldData()
537 Вызывает BindTriggeringInputActionToClick()
538 Вызывает BindInputMethodChangedDelegate()
539 Вызывает UpdateInputActionWidget()
541 Вызывает Super::NativeConstruct()
```

<a id="sym-598733"></a>

## UCommonButtonBase::NativeDestruct

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 544 · function

```
void UCommonButtonBase::NativeDestruct()
```

AST · строки 544–561

```
546 Вызывает Super::NativeDestruct()
548 Вызывает UnbindTriggeringInputActionToClick()
549 Вызывает UnbindInputMethodChangedDelegate()
551 Если (HoldTickerHandle.IsValid())
553   Вызывает FTSTicker::RemoveTicker(HoldTickerHandle)
554   Записывает в HoldTickerHandle значение nullptr
556 Если (HoldProgressRollbackTickerHandle.IsValid())
558   Вызывает FTSTicker::RemoveTicker(HoldProgressRollbackTickerHandle)
559   Записывает в HoldProgressRollbackTickerHandle значение nullptr
```

<a id="sym-598734"></a>

## UCommonButtonBase::SetIsEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 563 · function

```
void UCommonButtonBase::SetIsEnabled(bool bInIsEnabled)
```

AST · строки 563–589

```
565 Объявляет — bool bValueChanged = bButtonEnabled != bInIsEnabled;
568 Объявляет — bool bOldBroadcastState = bShouldBroadcastState;
569 Записывает в bShouldBroadcastState значение false
570 Если (bInIsEnabled)
572   Вызывает Super::SetIsEnabled(bInIsEnabled)
573   Вызывает EnableButton()
575 Иначе
577   Вызывает Super::SetIsEnabled(bInIsEnabled)
578   Вызывает DisableButton()
580 Записывает в bShouldBroadcastState значение bOldBroadcastState
582 Если (bValueChanged)
585   Вызывает BroadcastBinaryPostStateChange(UWidgetDisabledStateRegistration::Bit, !bInIsEnabled)
587   Вызывает HandleImplicitFocusLost()
```

<a id="sym-598735"></a>

## UCommonButtonBase::SetVisibility

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 592 · function

```
void UCommonButtonBase::SetVisibility(ESlateVisibility InVisibility)
```

AST · строки 592–602

```
594 Объявляет — bool bValueChanged = InVisibility != GetVisibility();
596 Вызывает Super::SetVisibility(InVisibility)
598 Если (bValueChanged)
600   Вызывает HandleImplicitFocusLost()
```

<a id="sym-598736"></a>

## UCommonButtonBase::NativeIsInteractable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 605 · function

```
bool UCommonButtonBase::NativeIsInteractable() const
```

Возвращает результат GetIsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 605–610

```
609 Возвращает GetIsEnabled()
```

<a id="sym-598737"></a>

## UCommonButtonBase::BindInputMethodChangedDelegate

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 612 · function

```
void UCommonButtonBase::BindInputMethodChangedDelegate()
```

AST · строки 612–620

```
614 Объявляет — UCommonInputSubsystem* CommonInputSubsystem = GetInputSubsystem();
615 Если (CommonInputSubsystem)
617   Вызывает CommonInputSubsystem->OnInputMethodChangedNative.AddUObject(this, &UCommonButtonBase::OnInputMethodChanged)
618   Вызывает UpdateHoldData(CommonInputSubsystem->GetDefaultInputType())
```

<a id="sym-598738"></a>

## UCommonButtonBase::UnbindInputMethodChangedDelegate

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 622 · function

```
void UCommonButtonBase::UnbindInputMethodChangedDelegate()
```

AST · строки 622–629

```
624 Объявляет — UCommonInputSubsystem* CommonInputSubsystem = GetInputSubsystem();
625 Если (CommonInputSubsystem)
627   Вызывает CommonInputSubsystem->OnInputMethodChangedNative.RemoveAll(this)
```

<a id="sym-598739"></a>

## UCommonButtonBase::OnInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 631 · function

```
void UCommonButtonBase::OnInputMethodChanged(ECommonInputType CurrentInputType)
```

AST · строки 631–643

```
633 Вызывает UpdateInputActionWidget()
634 Вызывает UpdateHoldData(CurrentInputType)
635 Вызывает HoldReset()
636 Вызывает NativeOnActionProgress(0.f)
637 Вызывает BP_OnInputMethodChanged(CurrentInputType)
639 Если (TriggeringBindingHandle.IsValid())
641   Вызывает TriggeringBindingHandle.ResetHold()
```

<a id="sym-598740"></a>

## UCommonButtonBase::IsHoverSimulationOnTouchAvailable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 645 · function

```
bool UCommonButtonBase::IsHoverSimulationOnTouchAvailable() const
```

Результат определяет оператор != для левого операнда UE::CommonUI::Private::EnableSimulateHoverOnTouchInput и правого операнда 0.

AST · строки 645–648

```
647 Возвращает UE::CommonUI::Private::EnableSimulateHoverOnTouchInput != 0
```

<a id="sym-598741"></a>

## UCommonButtonBase::ShouldProcessHoverEvent

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 650 · function

```
bool UCommonButtonBase::ShouldProcessHoverEvent(EHoverEventSource HoverReason)
```

AST · строки 650–684

```
652 Если (const UCommonInputSubsystem* CommonInputSubsystem = UCommonInputSubsystem::Get(GetOwningLocalPlayer()))
654   Если (CommonInputSubsystem->GetCurrentInputType() == ECommonInputType::Touch)
656     Если (HoverReason == EHoverEventSource::SimulationForTouch)
659       Если (UE::CommonUI::Private::EnableSimulateHoverOnTouchInput == 0)
661         Возвращает false
665       Если (UE::CommonUI::Private::EnableSimulateHoverOnTouchInput == 2 && !bSimulateHoverOnTouchInput)
667         Возвращает false
672     Если (UE::CommonUI::Private::EnableSimulateHoverOnTouchInput == 1 && !bSimulateHoverOnTouchInput)
674       Возвращает false
678     Возвращает true
683 Возвращает HoverReason != EHoverEventSource::SimulationForTouch
```

<a id="sym-598742"></a>

## UCommonButtonBase::UpdateHoldData

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 686 · function

```
void UCommonButtonBase::UpdateHoldData(ECommonInputType CurrentInputType)
```

AST · строки 686–712

```
688 Если (HoldData && bRequiresHold)
690   Объявляет — UCommonUIHoldData* CommonUIHoldBehaviorValues = HoldData.GetDefaultObject();
691   Если (CommonUIHoldBehaviorValues)
693     Выбор ветви — switch (CurrentInputType)
695       Ветка ECommonInputType::MouseAndKeyboard
696         Записывает в HoldTime значение CommonUIHoldBehaviorValues->KeyboardAndMouse.HoldTime
697         Записывает в HoldRollbackTime значение CommonUIHoldBehaviorValues->KeyboardAndMouse.HoldRollbackTime
698         Выходит из ближайшего цикла или switch — break;
699       Ветка ECommonInputType::Gamepad
700         Записывает в HoldTime значение CommonUIHoldBehaviorValues->Gamepad.HoldTime
701         Записывает в HoldRollbackTime значение CommonUIHoldBehaviorValues->Gamepad.HoldRollbackTime
702         Выходит из ближайшего цикла или switch — break;
703       Ветка ECommonInputType::Touch
704         Записывает в HoldTime значение CommonUIHoldBehaviorValues->Touch.HoldTime
705         Записывает в HoldRollbackTime значение CommonUIHoldBehaviorValues->Touch.HoldRollbackTime
706         Выходит из ближайшего цикла или switch — break;
707       Ветка default
708         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-598743"></a>

## UCommonButtonBase::BindTriggeringInputActionToClick

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 714 · function

```
void UCommonButtonBase::BindTriggeringInputActionToClick()
```

AST · строки 714–746

```
716 Если (!TriggeredInputAction.IsNull())
718   Завершает вызов без значения
721 Если (CommonUI::IsEnhancedInputSupportEnabled() && TriggeringEnhancedInputAction && !TriggeringBindingHandle.IsValid())
723   Объявляет — FBindUIActionArgs BindArgs(TriggeringEnhancedInputAction, false, FSimpleDelegate::CreateUObject(this, &UCommonButtonBase::HandleTriggeringActionCommited));
724   Вызывает BindArgs.OnHoldActionProgressed.BindUObject(this, &UCommonButtonBase::NativeOnActionProgress)
725   Вызывает BindArgs.OnHoldActionPressed.BindUObject(this, &UCommonButtonBase::NativeOnPressed)
726   Вызывает BindArgs.OnHoldActionReleased.BindUObject(this, &UCommonButtonBase::NativeOnReleased)
727   Записывает в BindArgs.bIsPersistent значение bIsPersistentBinding
729   Записывает в BindArgs.InputMode значение InputModeOverride
731   Записывает в TriggeringBindingHandle значение RegisterUIActionBinding(BindArgs)
733 Иначе
733   Если (!TriggeringInputAction.IsNull() && !TriggeringBindingHandle.IsValid())
735     Объявляет — FBindUIActionArgs BindArgs(TriggeringInputAction, false, FSimpleDelegate::CreateUObject(this, &UCommonButtonBase::HandleTriggeringActionCommited));
736     Вызывает BindArgs.OnHoldActionProgressed.BindUObject(this, &UCommonButtonBase::NativeOnActionProgress)
737     Вызывает BindArgs.OnHoldActionPressed.BindUObject(this, &UCommonButtonBase::NativeOnPressed)
738     Вызывает BindArgs.OnHoldActionReleased.BindUObject(this, &UCommonButtonBase::NativeOnReleased)
739     Записывает в BindArgs.bIsPersistent значение bIsPersistentBinding
740     Записывает в BindArgs.bForceHold значение GetConvertInputActionToHold()
742     Записывает в BindArgs.InputMode значение InputModeOverride
744     Записывает в TriggeringBindingHandle значение RegisterUIActionBinding(BindArgs)
```

<a id="sym-598744"></a>

## UCommonButtonBase::UnbindTriggeringInputActionToClick

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 748 · function

```
void UCommonButtonBase::UnbindTriggeringInputActionToClick()
```

AST · строки 748–762

```
750 Если (!TriggeredInputAction.IsNull())
752   Завершает вызов без значения
755 Если (TriggeringBindingHandle.IsValid())
757   Вызывает TriggeringBindingHandle.Unregister()
760 Записывает в CurrentHoldTime значение 0.f
761 Записывает в CurrentHoldProgress значение 0.f
```

<a id="sym-598745"></a>

## UCommonButtonBase::HandleTriggeringActionCommited

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 764 · function

```
void UCommonButtonBase::HandleTriggeringActionCommited(bool & bPassthrough)
```

Передаёт управление HandleTriggeringActionCommited без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 764–767

```
766 Вызывает HandleTriggeringActionCommited()
```

<a id="sym-598746"></a>

## UCommonButtonBase::HandleTriggeringActionCommited

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 769 · function

```
void UCommonButtonBase::HandleTriggeringActionCommited()
```

AST · строки 769–778

```
771 Если (IsInteractionEnabled())
774   Вызывает FSlateApplication::Get().PlaySound(NormalStyle.PressedSlateSound)
775   Вызывает BP_OnInputActionTriggered()
777 Вызывает HandleButtonClicked()
```

<a id="sym-598747"></a>

## UCommonButtonBase::DisableButtonWithReason

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 780 · function

```
void UCommonButtonBase::DisableButtonWithReason(const FText & DisabledReason)
```

AST · строки 780–784

```
782 Записывает в DisabledTooltipText значение DisabledReason
783 Вызывает SetIsEnabled(false)
```

<a id="sym-598748"></a>

## UCommonButtonBase::SetIsInteractionEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 786 · function

```
void UCommonButtonBase::SetIsInteractionEnabled(bool bInIsInteractionEnabled)
```

AST · строки 786–847

```
788 Если (bInteractionEnabled == bInIsInteractionEnabled)
790   Завершает вызов без значения
793 Объявляет — const bool bWasHovered = IsHovered();
795 Записывает в bInteractionEnabled значение bInIsInteractionEnabled
797 Если (RootButton.IsValid())
799   Если (bInteractionEnabled)
802     Если (!GetSelected() || bToggleable)
804       Вызывает RootButton->SetInteractionEnabled(true)
807     Если (bApplyAlphaOnDisable)
809       Объявляет — FLinearColor ButtonColor = RootButton->GetColorAndOpacity();
810       Записывает в ButtonColor.A значение 1.f
811       Вызывает RootButton->SetColorAndOpacity(ButtonColor)
814   Иначе
816     Вызывает RootButton->SetInteractionEnabled(false)
818     Если (bApplyAlphaOnDisable)
820       Объявляет — FLinearColor ButtonColor = RootButton->GetColorAndOpacity();
821       Записывает в ButtonColor.A значение 0.5f
822       Вызывает RootButton->SetColorAndOpacity(ButtonColor)
827 Вызывает UpdateInputActionWidgetVisibility()
829 Если (ShouldProcessHoverEvent(EHoverEventSource::InteractabilityChanged))
832   Объявляет — const bool bIsHoveredNow = IsHovered();
833   Если (bWasHovered != bIsHoveredNow)
835     Если (bIsHoveredNow)
837       Вызывает NativeOnHovered()
839     Иначе
841       Вызывает NativeOnUnhovered()
846 Вызывает SetButtonStyle()
```

<a id="sym-598749"></a>

## UCommonButtonBase::SetHideInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 849 · function

```
void UCommonButtonBase::SetHideInputAction(bool bInHideInputAction)
```

AST · строки 849–854

```
851 Записывает в bHideInputAction значение bInHideInputAction
853 Вызывает UpdateInputActionWidgetVisibility()
```

<a id="sym-598750"></a>

## UCommonButtonBase::SetHideInputActionWithKeyboard

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 856 · function

```
void UCommonButtonBase::SetHideInputActionWithKeyboard(bool bInHideInputActionWithKeyboard)
```

AST · строки 856–861

```
858 Записывает в bHideInputActionWithKeyboard значение bInHideInputActionWithKeyboard
860 Вызывает UpdateInputActionWidgetVisibility()
```

<a id="sym-598751"></a>

## UCommonButtonBase::IsInteractionEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 863 · function

```
bool UCommonButtonBase::IsInteractionEnabled() const
```

AST · строки 863–867

```
865 Объявляет — ESlateVisibility Vis = GetVisibility();
866 Возвращает GetIsEnabled() && bButtonEnabled && bInteractionEnabled && (Vis != ESlateVisibility::Collapsed) && (Vis != ESlateVisibility::Hidden)
```

<a id="sym-598752"></a>

## UCommonButtonBase::IsHovered

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 869 · function

```
bool UCommonButtonBase::IsHovered() const
```

AST · строки 869–872

```
871 Возвращает RootButton.IsValid() && RootButton->IsHovered()
```

<a id="sym-598753"></a>

## UCommonButtonBase::IsPressed

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 874 · function

```
bool UCommonButtonBase::IsPressed() const
```

AST · строки 874–877

```
876 Возвращает RootButton.IsValid() && RootButton->IsPressed()
```

<a id="sym-598754"></a>

## UCommonButtonBase::SetClickMethod

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 879 · function

```
void UCommonButtonBase::SetClickMethod(EButtonClickMethod::Type InClickMethod)
```

AST · строки 879–886

```
881 Записывает в ClickMethod значение InClickMethod
882 Если (RootButton.IsValid())
884   Вызывает RootButton->SetClickMethod(ClickMethod)
```

<a id="sym-598755"></a>

## UCommonButtonBase::SetTouchMethod

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 888 · function

```
void UCommonButtonBase::SetTouchMethod(EButtonTouchMethod::Type InTouchMethod)
```

AST · строки 888–895

```
890 Записывает в TouchMethod значение InTouchMethod
891 Если (RootButton.IsValid())
893   Вызывает RootButton->SetTouchMethod(InTouchMethod)
```

<a id="sym-598756"></a>

## UCommonButtonBase::SetPressMethod

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 897 · function

```
void UCommonButtonBase::SetPressMethod(EButtonPressMethod::Type InPressMethod)
```

AST · строки 897–904

```
899 Записывает в PressMethod значение InPressMethod
900 Если (RootButton.IsValid())
902   Вызывает RootButton->SetPressMethod(InPressMethod)
```

<a id="sym-598757"></a>

## UCommonButtonBase::SetIsSelectable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 906 · function

```
void UCommonButtonBase::SetIsSelectable(bool bInIsSelectable)
```

AST · строки 906–917

```
908 Если (bInIsSelectable != bSelectable)
910   Записывает в bSelectable значение bInIsSelectable
912   Если (bSelected && !bInIsSelectable)
914     Вызывает SetSelectedInternal(false)
```

<a id="sym-598758"></a>

## UCommonButtonBase::SetIsInteractableWhenSelected

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 919 · function

```
void UCommonButtonBase::SetIsInteractableWhenSelected(bool bInInteractableWhenSelected)
```

AST · строки 919–929

```
921 Если (bInInteractableWhenSelected != bInteractableWhenSelected)
923   Записывает в bInteractableWhenSelected значение bInInteractableWhenSelected
924   Если (GetSelected() && !bToggleable)
926     Вызывает SetIsInteractionEnabled(bInInteractableWhenSelected)
```

<a id="sym-598759"></a>

## UCommonButtonBase::GetConvertInputActionToHold

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 931 · function

```
bool UCommonButtonBase::GetConvertInputActionToHold()
```

AST · строки 931–934

```
933 Возвращает bRequiresHold
```

<a id="sym-598760"></a>

## UCommonButtonBase::NativeOnActionProgress

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 936 · function

```
void UCommonButtonBase::NativeOnActionProgress(float HeldPercent)
```

AST · строки 936–944

```
938 Если (InputActionWidget)
940   Вызывает InputActionWidget->OnActionProgress(HeldPercent)
942 Вызывает OnActionProgress(HeldPercent)
943 Записывает в CurrentHoldProgress значение HeldPercent
```

<a id="sym-598761"></a>

## UCommonButtonBase::NativeOnHoldProgress

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 946 · function

```
bool UCommonButtonBase::NativeOnHoldProgress(float DeltaTime)
```

AST · строки 946–964

```
948 Если (HoldTime > UE_SMALL_NUMBER)
950   Обновляет CurrentHoldTime операцией += с FMath::Clamp(DeltaTime, 0.f, HoldTime)
951   Записывает в CurrentHoldProgress значение FMath::Clamp(CurrentHoldTime / HoldTime, 0.f, 1.f)
952   Вызывает NativeOnActionProgress(CurrentHoldProgress)
953   Если (CurrentHoldProgress >= 1.f)
955     Вызывает HandleTriggeringActionCommited()
956     Вызывает HoldReset()
957     Возвращает false
960   Возвращает true
962 Вызывает HoldReset()
963 Возвращает false
```

<a id="sym-598762"></a>

## UCommonButtonBase::NativeOnHoldProgressRollback

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 966 · function

```
bool UCommonButtonBase::NativeOnHoldProgressRollback(float DeltaTime)
```

AST · строки 966–987

```
968 Если (HoldTime > UE_SMALL_NUMBER && HoldRollbackTime > UE_SMALL_NUMBER)
970   Объявляет — const float HoldRollbackMultiplier = HoldTime / HoldRollbackTime;
971   Записывает в CurrentHoldTime значение FMath::Clamp(CurrentHoldTime - (DeltaTime * HoldRollbackMultiplier), 0.f, HoldRollbackTime)
972   Записывает в CurrentHoldProgress значение FMath::Clamp(CurrentHoldTime / HoldTime, 0.f, 1.f)
973   Вызывает NativeOnActionProgress(CurrentHoldProgress)
974   Если (CurrentHoldProgress <= 0.f)
976     Вызывает FTSTicker::RemoveTicker(HoldProgressRollbackTickerHandle)
977     Записывает в HoldProgressRollbackTickerHandle значение nullptr
979     Возвращает false
982   Возвращает true
984 Вызывает HoldReset()
986 Возвращает false
```

<a id="sym-598763"></a>

## UCommonButtonBase::HoldReset

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 989 · function

```
void UCommonButtonBase::HoldReset()
```

AST · строки 989–1003

```
991 Если (HoldTickerHandle.IsValid())
993   Вызывает FTSTicker::RemoveTicker(HoldTickerHandle)
994   Записывает в HoldTickerHandle значение nullptr
996 Если (HoldProgressRollbackTickerHandle.IsValid())
998   Вызывает FTSTicker::RemoveTicker(HoldProgressRollbackTickerHandle)
999   Записывает в HoldProgressRollbackTickerHandle значение nullptr
1001 Записывает в CurrentHoldTime значение 0.f
1002 Записывает в CurrentHoldProgress значение 0.f
```

<a id="sym-598764"></a>

## UCommonButtonBase::NativeOnActionComplete

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1005 · function

```
void UCommonButtonBase::NativeOnActionComplete()
```

AST · строки 1005–1012

```
1007 Если (InputActionWidget)
1009   Вызывает InputActionWidget->OnActionComplete()
1011 Вызывает OnActionComplete()
```

<a id="sym-598765"></a>

## UCommonButtonBase::SetIsToggleable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1014 · function

```
void UCommonButtonBase::SetIsToggleable(bool bInIsToggleable)
```

AST · строки 1014–1032

```
1016 Записывает в bToggleable значение bInIsToggleable
1019 Если (RootButton.IsValid())
1021   Если (!GetSelected() || bToggleable)
1023     Вызывает RootButton->SetInteractionEnabled(bInteractionEnabled)
1025   Иначе
1025     Если (GetSelected() && !bToggleable)
1027       Вызывает RootButton->SetInteractionEnabled(bInteractableWhenSelected)
1031 Вызывает UpdateInputActionWidgetVisibility()
```

<a id="sym-598766"></a>

## UCommonButtonBase::SetShouldUseFallbackDefaultInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1034 · function

```
void UCommonButtonBase::SetShouldUseFallbackDefaultInputAction(bool bInShouldUseFallbackDefaultInputAction)
```

AST · строки 1034–1039

```
1036 Записывает в bShouldUseFallbackDefaultInputAction значение bInShouldUseFallbackDefaultInputAction
1038 Вызывает UpdateInputActionWidget()
```

<a id="sym-598767"></a>

## UCommonButtonBase::SetIsSelected

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1041 · function

```
void UCommonButtonBase::SetIsSelected(bool InSelected,bool bGiveClickFeedback)
```

AST · строки 1041–1074

```
1043 Объявляет — const bool bWasHovered = IsHovered();
1045 Если (bSelectable && bSelected != InSelected)
1047   Если (!InSelected && bToggleable)
1049     Вызывает SetSelectedInternal(false)
1051   Иначе
1051     Если (InSelected)
1054       Вызывает SetSelectedInternal(true, bGiveClickFeedback)
1058 Если (ShouldProcessHoverEvent(EHoverEventSource::SelectionChanged))
1061   Объявляет — const bool bIsHoveredNow = IsHovered();
1062   Если (bWasHovered != bIsHoveredNow)
1064     Если (bIsHoveredNow)
1066       Вызывает NativeOnHovered()
1068     Иначе
1070       Вызывает NativeOnUnhovered()
```

<a id="sym-598768"></a>

## UCommonButtonBase::SetIsLocked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1076 · function

```
void UCommonButtonBase::SetIsLocked(bool bInIsLocked)
```

AST · строки 1076–1090

```
1078 Объявляет — bool bValueChanged = bInIsLocked != bLocked;
1080 Если (bValueChanged)
1082   Записывает в bLocked значение bInIsLocked
1084   Вызывает SetButtonStyle()
1086   Вызывает BP_OnLockedChanged(bLocked)
1088   Вызывает BroadcastBinaryPostStateChange(UWidgetLockedStateRegistration::Bit, bLocked)
```

<a id="sym-598769"></a>

## UCommonButtonBase::SetSelectedInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1092 · function

```
void UCommonButtonBase::SetSelectedInternal(bool bInSelected,bool bAllowSound,bool bBroadcast)
```

AST · строки 1092–1136

```
1094 Объявляет — bool bValueChanged = bInSelected != bSelected;
1096 Записывает в bSelected значение bInSelected
1098 Вызывает SetButtonStyle()
1100 Если (bSelected)
1102   Вызывает NativeOnSelected(bBroadcast)
1103   Если (!bToggleable && IsInteractable())
1107     Если (RootButton.IsValid())
1109       Вызывает RootButton->SetInteractionEnabled(bInteractableWhenSelected)
1113   Если (bAllowSound)
1116     Вызывает FSlateApplication::Get().PlaySound(NormalStyle.PressedSlateSound)
1119 Иначе
1122   Если (RootButton.IsValid())
1124     Вызывает RootButton->SetInteractionEnabled(bInteractionEnabled)
1127   Вызывает NativeOnDeselected(bBroadcast)
1130 Вызывает UpdateInputActionWidgetVisibility()
1132 Если (bValueChanged)
1134   Вызывает BroadcastBinaryPostStateChange(UWidgetSelectedStateRegistration::Bit, bSelected)
```

<a id="sym-598770"></a>

## UCommonButtonBase::RefreshDimensions

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1138 · function

```
void UCommonButtonBase::RefreshDimensions()
```

Передаёт управление RefreshDimensions с аргументами MinWidth, MinHeight, MaxWidth, MaxHeight. Сам вызов записан как отдельная инструкция.

AST · строки 1138–1141

```
1140 Вызывает RefreshDimensions(MinWidth, MinHeight, MaxWidth, MaxHeight)
```

<a id="sym-598771"></a>

## UCommonButtonBase::RefreshDimensions

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1143 · function

```
void UCommonButtonBase::RefreshDimensions(const int32 InMinWidth,const int32 InMinHeight,const int32 InMaxWidth,const int32 InMaxHeight)
```

AST · строки 1143–1177

```
1145 Если (RootButton.IsValid())
1147   Объявляет — const UCommonButtonStyle* const StyleCDO = GetStyleCDO();
1148   Вызывает RootButton->SetMinDesiredWidth(FMath::Max(InMinWidth, StyleCDO ? StyleCDO->MinWidth : 0))
1149   Вызывает RootButton->SetMinDesiredHeight(FMath::Max(InMinHeight, StyleCDO ? StyleCDO->MinHeight : 0))
1151   Если (!StyleCDO)
1153     Вызывает RootButton->SetMaxDesiredWidth(InMaxWidth)
1154     Вызывает RootButton->SetMaxDesiredHeight(InMaxHeight)
1156   Иначе
1158     Если (InMaxWidth > 0 && StyleCDO->MaxWidth > 0)
1160       Вызывает RootButton->SetMaxDesiredWidth(FMath::Min(InMaxWidth, StyleCDO->MaxWidth))
1162     Иначе
1164       Вызывает RootButton->SetMaxDesiredWidth(FMath::Max(InMaxWidth, StyleCDO->MaxWidth))
1167     Если (InMaxHeight > 0 && StyleCDO->MaxHeight > 0)
1169       Вызывает RootButton->SetMaxDesiredHeight(FMath::Min(InMaxHeight, StyleCDO->MaxHeight))
1171     Иначе
1173       Вызывает RootButton->SetMaxDesiredHeight(FMath::Max(InMaxHeight, StyleCDO->MaxHeight))
```

<a id="sym-598772"></a>

## UCommonButtonBase::NativeOnMouseEnter

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1179 · function

```
void UCommonButtonBase::NativeOnMouseEnter(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1179–1193

```
1181 Если (!InMouseEvent.IsTouchEvent())
1183   Вызывает Super::NativeOnMouseEnter(InGeometry, InMouseEvent)
1185   Если (GetIsEnabled() && bInteractionEnabled)
1187     Если (ShouldProcessHoverEvent(EHoverEventSource::MouseEvent))
1189       Вызывает NativeOnHovered()
```

<a id="sym-598773"></a>

## UCommonButtonBase::NativeOnMouseLeave

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1195 · function

```
void UCommonButtonBase::NativeOnMouseLeave(const FPointerEvent & InMouseEvent)
```

AST · строки 1195–1209

```
1197 Если (!InMouseEvent.IsTouchEvent())
1199   Вызывает Super::NativeOnMouseLeave(InMouseEvent)
1201   Если (GetIsEnabled() && bInteractionEnabled)
1203     Если (ShouldProcessHoverEvent(EHoverEventSource::MouseEvent))
1205       Вызывает NativeOnUnhovered()
```

<a id="sym-598774"></a>

## UCommonButtonBase::GetSelected

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1211 · function

```
bool UCommonButtonBase::GetSelected() const
```

AST · строки 1211–1214

```
1213 Возвращает bSelected
```

<a id="sym-598775"></a>

## UCommonButtonBase::GetLocked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1216 · function

```
bool UCommonButtonBase::GetLocked() const
```

AST · строки 1216–1219

```
1218 Возвращает bLocked
```

<a id="sym-598776"></a>

## UCommonButtonBase::ClearSelection

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1221 · function

```
void UCommonButtonBase::ClearSelection()
```

Передаёт управление SetSelectedInternal с аргументами  false, false . Сам вызов записан как отдельная инструкция.

AST · строки 1221–1224

```
1223 Вызывает SetSelectedInternal( false, false )
```

<a id="sym-598777"></a>

## UCommonButtonBase::SetShouldSelectUponReceivingFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1226 · function

```
void UCommonButtonBase::SetShouldSelectUponReceivingFocus(bool bInShouldSelectUponReceivingFocus)
```

AST · строки 1226–1232

```
1228 Если (ensure(bSelectable || !bInShouldSelectUponReceivingFocus))
1230   Записывает в bShouldSelectUponReceivingFocus значение bInShouldSelectUponReceivingFocus
```

<a id="sym-598778"></a>

## UCommonButtonBase::GetShouldSelectUponReceivingFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1234 · function

```
bool UCommonButtonBase::GetShouldSelectUponReceivingFocus() const
```

AST · строки 1234–1237

```
1236 Возвращает bShouldSelectUponReceivingFocus
```

<a id="sym-598779"></a>

## UCommonButtonBase::SetStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1239 · function

```
void UCommonButtonBase::SetStyle(TSubclassOf<UCommonButtonStyle> InStyle)
```

AST · строки 1239–1246

```
1241 Если (InStyle && Style != InStyle)
1243   Записывает в Style значение InStyle
1244   Вызывает BuildStyles()
```

<a id="sym-598780"></a>

## UCommonButtonBase::GetStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1248 · function

```
UCommonButtonStyle * UCommonButtonBase::GetStyle() const
```

AST · строки 1248–1251

```
1250 Возвращает const_cast<UCommonButtonStyle*>(GetStyleCDO())
```

<a id="sym-598781"></a>

## UCommonButtonBase::GetStyleCDO

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1253 · function

```
const UCommonButtonStyle * UCommonButtonBase::GetStyleCDO() const
```

AST · строки 1253–1263

```
1255 Если (Style)
1257   Если (const UCommonButtonStyle* CommonButtonStyle = Cast<UCommonButtonStyle>(Style->GetDefaultObject(false)))
1259     Возвращает CommonButtonStyle
1262 Возвращает nullptr
```

<a id="sym-598782"></a>

## UCommonButtonBase::GetCurrentButtonPadding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1265 · function

```
void UCommonButtonBase::GetCurrentButtonPadding(FMargin & OutButtonPadding) const
```

AST · строки 1265–1271

```
1267 Если (const UCommonButtonStyle* CommonButtonStyle = GetStyleCDO())
1269   Вызывает CommonButtonStyle->GetButtonPadding( OutButtonPadding)
```

<a id="sym-598783"></a>

## UCommonButtonBase::GetCurrentCustomPadding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1273 · function

```
void UCommonButtonBase::GetCurrentCustomPadding(FMargin & OutCustomPadding) const
```

AST · строки 1273–1279

```
1275 Если (const UCommonButtonStyle* CommonButtonStyle = GetStyleCDO())
1277   Вызывает CommonButtonStyle->GetCustomPadding(OutCustomPadding)
```

<a id="sym-598784"></a>

## UCommonButtonBase::GetCurrentTextStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1281 · function

```
UCommonTextStyle * UCommonButtonBase::GetCurrentTextStyle() const
```

AST · строки 1281–1316

```
1283 Если (const UCommonButtonStyle* CommonButtonStyle = GetStyleCDO())
1285   Объявляет — UCommonTextStyle* CurrentTextStyle = nullptr;
1286   Если (!bButtonEnabled)
1288     Записывает в CurrentTextStyle значение CommonButtonStyle->GetDisabledTextStyle()
1290   Иначе
1290     Если (bSelected)
1292       Если (IsHovered())
1294         Записывает в CurrentTextStyle значение CommonButtonStyle->GetSelectedHoveredTextStyle()
1296       Если (CurrentTextStyle == nullptr)
1298         Записывает в CurrentTextStyle значение CommonButtonStyle->GetSelectedTextStyle()
1302   Если (CurrentTextStyle == nullptr)
1304     Если (IsHovered())
1306       Записывает в CurrentTextStyle значение CommonButtonStyle->GetNormalHoveredTextStyle()
1308     Если (CurrentTextStyle == nullptr)
1310       Записывает в CurrentTextStyle значение CommonButtonStyle->GetNormalTextStyle()
1313   Возвращает CurrentTextStyle
1315 Возвращает nullptr
```

<a id="sym-598785"></a>

## UCommonButtonBase::GetCurrentTextStyleClass

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1318 · function

```
TSubclassOf<UCommonTextStyle> UCommonButtonBase::GetCurrentTextStyleClass() const
```

AST · строки 1318–1325

```
1320 Если (UCommonTextStyle* CurrentTextStyle = GetCurrentTextStyle())
1322   Возвращает CurrentTextStyle->GetClass()
1324 Возвращает nullptr
```

<a id="sym-598786"></a>

## UCommonButtonBase::SetMinDimensions

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1327 · function

```
void UCommonButtonBase::SetMinDimensions(int32 InMinWidth,int32 InMinHeight)
```

AST · строки 1327–1346

```
1329 Записывает в InMinWidth значение FMath::Max(InMinWidth, 0)
1330 Записывает в InMinHeight значение FMath::Max(InMinHeight, 0)
1332 Если (UE::CommonUI::Private::bDisableDimensionValueSetInDesignTime && IsDesignTime())
1334   Если (RootButton.IsValid())
1336     Вызывает RefreshDimensions(InMinWidth, InMinHeight, RootButton->GetMaxWidth(), RootButton->GetMaxHeight())
1339 Иначе
1341   Записывает в MinWidth значение InMinWidth
1342   Записывает в MinHeight значение InMinHeight
1344   Вызывает RefreshDimensions()
```

<a id="sym-598787"></a>

## UCommonButtonBase::SetMaxDimensions

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1348 · function

```
void UCommonButtonBase::SetMaxDimensions(int32 InMaxWidth,int32 InMaxHeight)
```

AST · строки 1348–1367

```
1350 Записывает в InMaxWidth значение FMath::Max(InMaxWidth, RootButton.IsValid() ? RootButton->GetMinWidth() : 0)
1351 Записывает в InMaxHeight значение FMath::Max(InMaxHeight, RootButton.IsValid() ? RootButton->GetMinHeight() : 0)
1353 Если (UE::CommonUI::Private::bDisableDimensionValueSetInDesignTime && IsDesignTime())
1355   Если (RootButton.IsValid())
1357     Вызывает RefreshDimensions(RootButton->GetMinWidth(), RootButton->GetMinHeight(), InMaxWidth, InMaxHeight)
1360 Иначе
1362   Записывает в MaxWidth значение InMaxWidth
1363   Записывает в MaxHeight значение InMaxHeight
1365   Вызывает RefreshDimensions()
```

<a id="sym-598788"></a>

## UCommonButtonBase::SetActionDisplayName

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1369 · function

```
void UCommonButtonBase::SetActionDisplayName(const FText & InDisplayName)
```

AST · строки 1369–1380

```
1371 Если (!TriggeringBindingHandle.IsValid())
1373   Завершает вызов без значения
1376 Если (!TriggeringBindingHandle.GetDisplayName().EqualTo(InDisplayName))
1378   Вызывает TriggeringBindingHandle.SetDisplayName(InDisplayName)
```

<a id="sym-598789"></a>

## UCommonButtonBase::SetTriggeredInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1382 · function

```
void UCommonButtonBase::SetTriggeredInputAction(const FDataTableRowHandle & InputActionRow)
```

AST · строки 1382–1392

```
1384 Вызывает UnbindTriggeringInputActionToClick()
1386 Записывает в TriggeringInputAction значение {}
1387 Записывает в TriggeringEnhancedInputAction значение nullptr
1388 Записывает в TriggeredInputAction значение InputActionRow
1389 Вызывает UpdateInputActionWidget()
1391 Вызывает OnTriggeredInputActionChanged(InputActionRow)
```

<a id="sym-598790"></a>

## UCommonButtonBase::SetTriggeringInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1394 · function

```
void UCommonButtonBase::SetTriggeringInputAction(const FDataTableRowHandle & InputActionRow)
```

AST · строки 1394–1414

```
1396 Если (TriggeringInputAction != InputActionRow)
1398   Вызывает UnbindTriggeringInputActionToClick()
1400   Записывает в TriggeredInputAction значение {}
1401   Записывает в TriggeringEnhancedInputAction значение nullptr
1402   Записывает в TriggeringInputAction значение InputActionRow
1404   Если (!IsDesignTime())
1406     Вызывает BindTriggeringInputActionToClick()
1410   Вызывает UpdateInputActionWidget()
1412   Вызывает OnTriggeringInputActionChanged(InputActionRow)
```

<a id="sym-598791"></a>

## UCommonButtonBase::SetTriggeringEnhancedInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1416 · function

```
void UCommonButtonBase::SetTriggeringEnhancedInputAction(UInputAction * InInputAction)
```

AST · строки 1416–1436

```
1418 Если (CommonUI::IsEnhancedInputSupportEnabled() && TriggeringEnhancedInputAction != InInputAction)
1420   Вызывает UnbindTriggeringInputActionToClick()
1422   Записывает в TriggeredInputAction значение {}
1423   Записывает в TriggeringInputAction значение {}
1424   Записывает в TriggeringEnhancedInputAction значение InInputAction
1426   Если (!IsDesignTime())
1428     Вызывает BindTriggeringInputActionToClick()
1432   Вызывает UpdateInputActionWidget()
1434   Вызывает OnTriggeringEnhancedInputActionChanged(InInputAction)
```

<a id="sym-598792"></a>

## UCommonButtonBase::GetInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1438 · function

```
bool UCommonButtonBase::GetInputAction(FDataTableRowHandle & InputActionRow) const
```

AST · строки 1438–1458

```
1440 Объявляет — bool bBothActionsSet = !TriggeringInputAction.IsNull() && !TriggeredInputAction.IsNull();
1441 Объявляет — bool bNoActionSet = TriggeringInputAction.IsNull() && TriggeredInputAction.IsNull();
1443 Если (bBothActionsSet || bNoActionSet)
1445   Возвращает false
1448 Если (!TriggeringInputAction.IsNull())
1450   Записывает в InputActionRow значение TriggeringInputAction
1451   Возвращает true
1453 Иначе
1455   Записывает в InputActionRow значение TriggeredInputAction
1456   Возвращает true
```

<a id="sym-598793"></a>

## UCommonButtonBase::GetEnhancedInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1460 · function

```
UInputAction * UCommonButtonBase::GetEnhancedInputAction() const
```

AST · строки 1460–1463

```
1462 Возвращает TriggeringEnhancedInputAction
```

<a id="sym-598794"></a>

## UCommonButtonBase::GetSingleMaterialStyleMID

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1465 · function

```
UMaterialInstanceDynamic * UCommonButtonBase::GetSingleMaterialStyleMID() const
```

AST · строки 1465–1468

```
1467 Возвращает SingleMaterialStyleMID
```

<a id="sym-598795"></a>

## UCommonButtonBase::ExecuteTriggeredInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1470 · function

```
void UCommonButtonBase::ExecuteTriggeredInput()
```

AST · строки 1470–1472

```
1471 Пустое тело функции.
```

<a id="sym-598796"></a>

## UCommonButtonBase::UpdateInputActionWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1474 · function

```
void UCommonButtonBase::UpdateInputActionWidget()
```

AST · строки 1474–1522

```
1477 Если (GetGameInstance() && InputActionWidget)
1479   Объявляет — bool bIsEnhancedInputSupportEnabled = CommonUI::IsEnhancedInputSupportEnabled();
1482   Если (bIsEnhancedInputSupportEnabled && TriggeringEnhancedInputAction)
1484     Вызывает InputActionWidget->SetEnhancedInputAction(TriggeringEnhancedInputAction)
1487   Иначе
1487     Если (!TriggeringInputAction.IsNull())
1489       Вызывает InputActionWidget->SetInputAction(TriggeringInputAction)
1492     Иначе
1492       Если (!TriggeredInputAction.IsNull())
1494         Вызывает InputActionWidget->SetInputAction(TriggeredInputAction)
1497       Иначе
1497         Если (bShouldUseFallbackDefaultInputAction && bButtonEnabled && IsHovered())
1499           Объявляет — UInputAction* DefaultEnhancedClickAction = bIsEnhancedInputSupportEnabled ? ICommonInputModule::GetSettings().GetEnhancedInputClickAction() : nullptr;
1500           Если (DefaultEnhancedClickAction)
1502             Вызывает InputActionWidget->SetEnhancedInputAction(DefaultEnhancedClickAction)
1504           Иначе
1506             Вызывает InputActionWidget->SetInputAction(ICommonInputModule::GetSettings().GetDefaultClickAction())
1509         Иначе
1511           Если (bIsEnhancedInputSupportEnabled)
1513             Вызывает InputActionWidget->SetEnhancedInputAction(nullptr)
1516           Объявляет — FDataTableRowHandle EmptyStateHandle;
1517           Вызывает InputActionWidget->SetInputAction(EmptyStateHandle)
1520   Вызывает UpdateInputActionWidgetVisibility()
```

<a id="sym-598797"></a>

## UCommonButtonBase::HandleButtonClicked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1524 · function

```
void UCommonButtonBase::HandleButtonClicked()
```

AST · строки 1524–1551

```
1528 Если (IsInteractionEnabled())
1532   Если (bRequiresHold && CurrentHoldProgress < 1.f)
1534     Завершает вызов без значения
1537   Если (bTriggerClickedAfterSelection)
1539     Вызывает SetIsSelected(!bSelected, false)
1540     Вызывает NativeOnClicked()
1542   Иначе
1544     Вызывает NativeOnClicked()
1545     Вызывает SetIsSelected(!bSelected, false)
1548   Вызывает ExecuteTriggeredInput()
1549   Вызывает HoldReset()
```

<a id="sym-598798"></a>

## UCommonButtonBase::HandleButtonDoubleClicked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1553 · function

```
FReply UCommonButtonBase::HandleButtonDoubleClicked()
```

AST · строки 1553–1558

```
1555 Записывает в bStopDoubleClickPropagation значение false
1556 Вызывает NativeOnDoubleClicked()
1557 Возвращает bStopDoubleClickPropagation ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-598799"></a>

## UCommonButtonBase::HandleFocusReceived

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1560 · function

```
void UCommonButtonBase::HandleFocusReceived()
```

AST · строки 1560–1577

```
1562 Если (bShouldSelectUponReceivingFocus && !GetSelected())
1564   Вызывает SetIsSelected(true, false)
1566 Вызывает OnFocusReceived().Broadcast()
1568 Если (CanSafelyRouteCall())
1570   Вызывает BP_OnFocusReceived()
1572   Если (OnButtonBaseFocused.IsBound())
1574     Вызывает OnButtonBaseFocused.Broadcast(this)
```

<a id="sym-598800"></a>

## UCommonButtonBase::HandleFocusLost

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1579 · function

```
void UCommonButtonBase::HandleFocusLost()
```

AST · строки 1579–1592

```
1581 Вызывает OnFocusLost().Broadcast()
1583 Если (CanSafelyRouteCall())
1585   Вызывает BP_OnFocusLost()
1587   Если (OnButtonBaseUnfocused.IsBound())
1589     Вызывает OnButtonBaseUnfocused.Broadcast(this)
```

<a id="sym-598801"></a>

## UCommonButtonBase::HandleButtonPressed

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1594 · function

```
void UCommonButtonBase::HandleButtonPressed()
```

AST · строки 1594–1619

```
1596 Вызывает NativeOnPressed()
1598 Объявляет — UCommonInputSubsystem* CommonInputSubsystem = GetInputSubsystem();
1600 Если (ShouldProcessHoverEvent(EHoverEventSource::SimulationForTouch))
1602   Вызывает NativeOnHovered()
1605 Если (bRequiresHold && HoldTime > 0.f)
1608   Записывает в HoldTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UCommonButtonBase::NativeOnHoldProgress))
1609   Если (HoldProgressRollbackTickerHandle.IsValid())
1611     Вызывает FTSTicker::RemoveTicker(HoldProgressRollbackTickerHandle)
1612     Записывает в HoldProgressRollbackTickerHandle значение nullptr
1615 Если (TriggeringBindingHandle.IsValid())
1617   Вызывает TriggeringBindingHandle.ResetHold()
```

<a id="sym-598802"></a>

## UCommonButtonBase::HandleButtonReleased

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1621 · function

```
void UCommonButtonBase::HandleButtonReleased()
```

AST · строки 1621–1648

```
1623 Вызывает NativeOnReleased()
1625 Объявляет — UCommonInputSubsystem* CommonInputSubsystem = GetInputSubsystem();
1627 Если (ShouldProcessHoverEvent(EHoverEventSource::SimulationForTouch))
1630   Вызывает NativeOnUnhovered()
1633 Если (bRequiresHold && HoldTime > 0.f)
1635   Если (HoldRollbackTime <= UE_SMALL_NUMBER)
1637     Вызывает HoldReset()
1639   Иначе
1642     Записывает в HoldProgressRollbackTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UCommonButtonBase::NativeOnHoldProgressRollback))
1644     Вызывает FTSTicker::RemoveTicker(HoldTickerHandle)
1645     Записывает в HoldTickerHandle значение nullptr
```

<a id="sym-598803"></a>

## UCommonButtonBase::HandleButtonDragDetected

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1650 · function

```
FReply UCommonButtonBase::HandleButtonDragDetected(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

AST · строки 1650–1662

```
1653 Объявляет — UDragDropOperation* Operation = nullptr;
1654 Вызывает NativeOnDragDetected(MyGeometry, PointerEvent, Operation)
1656 Если (OnCommonButtonDragDetected().IsBound())
1658   Возвращает OnCommonButtonDragDetected().Execute(MyGeometry, PointerEvent)
1661 Возвращает FReply::Unhandled()
```

<a id="sym-598804"></a>

## UCommonButtonBase::HandleButtonDragEnter

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1664 · function

```
void UCommonButtonBase::HandleButtonDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1664–1674

```
1666 Объявляет — TSharedPtr<FUMGDragDropOp> NativeOp = DragDropEvent.GetOperationAs<FUMGDragDropOp>();
1668 Если (NativeOp.IsValid())
1670   Вызывает NativeOnDragEnter(MyGeometry, DragDropEvent, NativeOp->GetOperation())
1673 Вызывает OnCommonButtonDragEnter().ExecuteIfBound(MyGeometry, DragDropEvent)
```

<a id="sym-598805"></a>

## UCommonButtonBase::HandleButtonDragLeave

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1676 · function

```
void UCommonButtonBase::HandleButtonDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 1676–1686

```
1678 Объявляет — TSharedPtr<FUMGDragDropOp> NativeOp = DragDropEvent.GetOperationAs<FUMGDragDropOp>();
1680 Если (NativeOp.IsValid())
1682   Вызывает NativeOnDragLeave(DragDropEvent, NativeOp->GetOperation())
1685 Вызывает OnCommonButtonDragLeave().ExecuteIfBound(DragDropEvent)
```

<a id="sym-598806"></a>

## UCommonButtonBase::HandleButtonDragOver

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1688 · function

```
FReply UCommonButtonBase::HandleButtonDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1688–1705

```
1690 Объявляет — TSharedPtr<FUMGDragDropOp> NativeOp = DragDropEvent.GetOperationAs<FUMGDragDropOp>();
1691 Если (NativeOp.IsValid())
1693   Если (NativeOnDragOver(MyGeometry, DragDropEvent, NativeOp->GetOperation()))
1695     Возвращает FReply::Handled()
1699 Если (OnCommonButtonDragOver().IsBound())
1701   Возвращает OnCommonButtonDragOver().Execute(MyGeometry, DragDropEvent)
1704 Возвращает FReply::Unhandled()
```

<a id="sym-598807"></a>

## UCommonButtonBase::HandleButtonDrop

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1707 · function

```
FReply UCommonButtonBase::HandleButtonDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1707–1724

```
1709 Объявляет — TSharedPtr<FUMGDragDropOp> NativeOp = DragDropEvent.GetOperationAs<FUMGDragDropOp>();
1710 Если (NativeOp.IsValid())
1712   Если (NativeOnDrop(MyGeometry, DragDropEvent, NativeOp->GetOperation()))
1714     Возвращает FReply::Handled()
1718 Если (OnCommonButtonDrop().IsBound())
1720   Возвращает OnCommonButtonDrop().Execute(MyGeometry, DragDropEvent)
1723 Возвращает FReply::Unhandled()
```

<a id="sym-598808"></a>

## UCommonButtonBase::NativeOnFocusReceived

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1726 · function

```
FReply UCommonButtonBase::NativeOnFocusReceived(const FGeometry & InGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 1726–1736

```
1728 Объявляет — FReply Reply = Super::NativeOnFocusReceived(InGeometry, InFocusEvent);
1730 Если (!Reply.IsEventHandled() && RootButton.IsValid() && RootButton->GetCommonButton().IsValid())
1732   Записывает в Reply значение FReply::Handled().SetUserFocus(RootButton->GetCommonButton().ToSharedRef(), InFocusEvent.GetCause())
1735 Возвращает Reply
```

<a id="sym-598809"></a>

## UCommonButtonBase::NativeOnSelected

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1738 · function

```
void UCommonButtonBase::NativeOnSelected(bool bBroadcast)
```

AST · строки 1738–1749

```
1740 Вызывает BP_OnSelected()
1742 Если (bBroadcast)
1744   Вызывает OnIsSelectedChanged().Broadcast(true)
1745   Вызывает OnSelectedChangedBase.Broadcast(this, true)
1746   Вызывает OnButtonBaseSelected.Broadcast(this)
1748 Вызывает NativeOnCurrentTextStyleChanged()
```

<a id="sym-598810"></a>

## UCommonButtonBase::NativeOnDeselected

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1751 · function

```
void UCommonButtonBase::NativeOnDeselected(bool bBroadcast)
```

AST · строки 1751–1762

```
1753 Вызывает BP_OnDeselected()
1755 Если (bBroadcast)
1757   Вызывает OnIsSelectedChanged().Broadcast(false)
1758   Вызывает OnSelectedChangedBase.Broadcast(this, false)
1759   Вызывает OnButtonBaseUnselected.Broadcast(this)
1761 Вызывает NativeOnCurrentTextStyleChanged()
```

<a id="sym-598811"></a>

## UCommonButtonBase::NativeOnHovered

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1764 · function

```
void UCommonButtonBase::NativeOnHovered()
```

AST · строки 1764–1785

```
1766 Если (!ShouldProcessHoverEvent(EHoverEventSource::Unknown))
1768   Завершает вызов без значения
1771 Вызывает BP_OnHovered()
1772 Вызывает OnHovered().Broadcast()
1774 Если (OnButtonBaseHovered.IsBound())
1776   Вызывает OnButtonBaseHovered.Broadcast(this)
1779 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
1781 Вызывает NativeOnCurrentTextStyleChanged()
1782 Вызывает UpdateInputActionWidget()
1784 Вызывает BroadcastBinaryPostStateChange(UWidgetHoveredStateRegistration::Bit, true)
```

<a id="sym-598812"></a>

## UCommonButtonBase::NativeOnUnhovered

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1787 · function

```
void UCommonButtonBase::NativeOnUnhovered()
```

AST · строки 1787–1808

```
1789 Если (!ShouldProcessHoverEvent(EHoverEventSource::Unknown))
1791   Завершает вызов без значения
1794 Вызывает BP_OnUnhovered()
1795 Вызывает OnUnhovered().Broadcast()
1797 Если (OnButtonBaseUnhovered.IsBound())
1799   Вызывает OnButtonBaseUnhovered.Broadcast(this)
1802 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
1804 Вызывает NativeOnCurrentTextStyleChanged()
1805 Вызывает UpdateInputActionWidget()
1807 Вызывает BroadcastBinaryPostStateChange(UWidgetHoveredStateRegistration::Bit, false)
```

<a id="sym-598813"></a>

## UCommonButtonBase::NativeOnClicked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1810 · function

```
void UCommonButtonBase::NativeOnClicked()
```

AST · строки 1810–1843

```
1812 Если (!GetLocked())
1814   Вызывает BP_OnClicked()
1815   Вызывает OnClicked().Broadcast()
1816   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::ClickEvent)
1817   Если (OnButtonBaseClicked.IsBound())
1819     Вызывает OnButtonBaseClicked.Broadcast(this)
1822   Объявляет — FString ButtonName, ABTestName, ExtraData;
1823   Если (GetButtonAnalyticInfo(ButtonName, ABTestName, ExtraData))
1825     Объявляет — UCommonUISubsystemBase* CommonUISubsystem = GetUISubsystem();
1826     Если (GetGameInstance())
1828       Вызывает check(CommonUISubsystem)
1830       Вызывает CommonUISubsystem->FireEvent_ButtonClicked(ButtonName, ABTestName, ExtraData)
1834 Иначе
1836   Вызывает BP_OnLockClicked()
1837   Вызывает OnLockClicked().Broadcast()
1838   Если (OnButtonBaseLockClicked.IsBound())
1840     Вызывает OnButtonBaseLockClicked.Broadcast(this)
```

<a id="sym-598814"></a>

## UCommonButtonBase::NativeOnDoubleClicked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1845 · function

```
void UCommonButtonBase::NativeOnDoubleClicked()
```

AST · строки 1845–1865

```
1847 Если (!GetLocked())
1849   Вызывает BP_OnDoubleClicked()
1850   Вызывает OnDoubleClicked().Broadcast()
1851   Если (OnButtonBaseDoubleClicked.IsBound())
1853     Вызывает OnButtonBaseDoubleClicked.Broadcast(this)
1856 Иначе
1858   Вызывает BP_OnLockDoubleClicked()
1859   Вызывает OnLockDoubleClicked().Broadcast()
1860   Если (OnButtonBaseLockDoubleClicked.IsBound())
1862     Вызывает OnButtonBaseLockDoubleClicked.Broadcast(this)
```

<a id="sym-598815"></a>

## UCommonButtonBase::StopDoubleClickPropagation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1867 · function

```
void UCommonButtonBase::StopDoubleClickPropagation()
```

Выполняет присваивание bStopDoubleClickPropagation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1867–1870

```
1869 Записывает в bStopDoubleClickPropagation значение true
```

<a id="sym-598816"></a>

## UCommonButtonBase::NativeOnPressed

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1872 · function

```
void UCommonButtonBase::NativeOnPressed()
```

AST · строки 1872–1878

```
1874 Вызывает HoldReset()
1875 Вызывает BP_OnPressed()
1876 Вызывает OnPressed().Broadcast()
1877 Вызывает BroadcastBinaryPostStateChange(UWidgetPressedStateRegistration::Bit, true)
```

<a id="sym-598817"></a>

## UCommonButtonBase::NativeOnReleased

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1880 · function

```
void UCommonButtonBase::NativeOnReleased()
```

AST · строки 1880–1885

```
1882 Вызывает BP_OnReleased()
1883 Вызывает OnReleased().Broadcast()
1884 Вызывает BroadcastBinaryPostStateChange(UWidgetPressedStateRegistration::Bit, false)
```

<a id="sym-598818"></a>

## UCommonButtonBase::NativeOnDragDetected

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1887 · function

```
void UCommonButtonBase::NativeOnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent,UDragDropOperation * & OutOperation)
```

AST · строки 1887–1894

```
1889 Если (OnButtonBaseDragDetected.IsBound())
1891   Вызывает OnButtonBaseDragDetected.Broadcast(this, InGeometry, OutOperation)
1893 Вызывает Super::NativeOnDragDetected(InGeometry, InMouseEvent, OutOperation)
```

<a id="sym-598819"></a>

## UCommonButtonBase::NativeOnDragEnter

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1896 · function

```
void UCommonButtonBase::NativeOnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent,UDragDropOperation * InOperation)
```

AST · строки 1896–1903

```
1898 Если (OnButtonBaseDragEnter.IsBound())
1900   Вызывает OnButtonBaseDragEnter.Broadcast(this, InGeometry, InOperation)
1902 Вызывает Super::NativeOnDragEnter(InGeometry, InDragDropEvent, InOperation)
```

<a id="sym-598820"></a>

## UCommonButtonBase::NativeOnDragLeave

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1905 · function

```
void UCommonButtonBase::NativeOnDragLeave(const FDragDropEvent & InDragDropEvent,UDragDropOperation * InOperation)
```

AST · строки 1905–1912

```
1907 Если (OnButtonBaseDragLeave.IsBound())
1909   Вызывает OnButtonBaseDragLeave.Broadcast(this, InOperation)
1911 Вызывает Super::NativeOnDragLeave(InDragDropEvent, InOperation)
```

<a id="sym-598821"></a>

## UCommonButtonBase::NativeOnDragOver

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1914 · function

```
bool UCommonButtonBase::NativeOnDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent,UDragDropOperation * InOperation)
```

AST · строки 1914–1921

```
1916 Если (OnButtonBaseDragOver.IsBound())
1918   Вызывает OnButtonBaseDragOver.Broadcast(this,InGeometry, InOperation)
1920 Возвращает Super::NativeOnDragOver(InGeometry, InDragDropEvent, InOperation)
```

<a id="sym-598822"></a>

## UCommonButtonBase::NativeOnDrop

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1923 · function

```
bool UCommonButtonBase::NativeOnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent,UDragDropOperation * InOperation)
```

AST · строки 1923–1930

```
1925 Если (OnButtonBaseDrop.IsBound())
1927   Вызывает OnButtonBaseDrop.Broadcast(this, InGeometry, InOperation)
1929 Возвращает Super::NativeOnDrop(InGeometry, InDragDropEvent, InOperation)
```

<a id="sym-598823"></a>

## UCommonButtonBase::NativeOnEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1932 · function

```
void UCommonButtonBase::NativeOnEnabled()
```

AST · строки 1932–1936

```
1934 Вызывает BP_OnEnabled()
1935 Вызывает NativeOnCurrentTextStyleChanged()
```

<a id="sym-598824"></a>

## UCommonButtonBase::NativeOnDisabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1938 · function

```
void UCommonButtonBase::NativeOnDisabled()
```

AST · строки 1938–1942

```
1940 Вызывает BP_OnDisabled()
1941 Вызывает NativeOnCurrentTextStyleChanged()
```

<a id="sym-598825"></a>

## UCommonButtonBase::GetButtonAnalyticInfo

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1944 · function

```
bool UCommonButtonBase::GetButtonAnalyticInfo(FString & ButtonName,FString & ABTestName,FString & ExtraData) const
```

AST · строки 1944–1951

```
1946 Вызывает GetName(ButtonName)
1947 Записывает в ABTestName значение TEXT("None")
1948 Записывает в ExtraData значение TEXT("None")
1950 Возвращает true
```

<a id="sym-598826"></a>

## UCommonButtonBase::NativeOnCurrentTextStyleChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1953 · function

```
void UCommonButtonBase::NativeOnCurrentTextStyleChanged()
```

Передаёт управление OnCurrentTextStyleChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1953–1956

```
1955 Вызывает OnCurrentTextStyleChanged()
```

<a id="sym-598827"></a>

## UCommonButtonBase::BuildStyles

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 1958 · function

```
void UCommonButtonBase::BuildStyles()
```

AST · строки 1958–2078

```
1960 Если (const UCommonButtonStyle* CommonButtonStyle = GetStyleCDO())
1962   Объявляет — const FMargin& ButtonPadding = CommonButtonStyle->ButtonPadding;
1963   Объявляет — const FSlateBrush& DisabledBrush = CommonButtonStyle->Disabled;
1965   Объявляет — FSlateBrush DynamicSingleMaterialBrush;
1966   Если (CommonButtonStyle->bSingleMaterial)
1968     Записывает в DynamicSingleMaterialBrush значение CommonButtonStyle->SingleMaterialBrush
1971     Объявляет — UMaterialInterface* const BaseMaterial = Cast<UMaterialInterface>(DynamicSingleMaterialBrush.GetResourceObject());
1972     Записывает в SingleMaterialStyleMID значение BaseMaterial ? UMaterialInstanceDynamic::Create(BaseMaterial, this) : nullptr
1973     Если (SingleMaterialStyleMID)
1975       Вызывает DynamicSingleMaterialBrush.SetResourceObject(SingleMaterialStyleMID)
1978   Иначе
1980     Записывает в SingleMaterialStyleMID значение nullptr
1982   Объявляет — bool bHasPressedSlateSoundOverride = PressedSlateSoundOverride.GetResourceObject() != nullptr;
1983   Объявляет — bool bHasClickedSlateSoundOverride = ClickedSlateSoundOverride.GetResourceObject() != nullptr;
1984   Объявляет — bool bHasHoveredSlateSoundOverride = HoveredSlateSoundOverride.GetResourceObject() != nullptr;
1986   Записывает в NormalStyle.Normal значение CommonButtonStyle->bSingleMaterial ? DynamicSingleMaterialBrush : CommonButtonStyle->NormalBase
1987   Записывает в NormalStyle.Hovered значение CommonButtonStyle->bSingleMaterial ? DynamicSingleMaterialBrush : CommonButtonStyle->NormalHovered
1988   Записывает в NormalStyle.Pressed значение CommonButtonStyle->bSingleMaterial ? DynamicSingleMaterialBrush : CommonButtonStyle->NormalPressed
1989   Записывает в NormalStyle.Disabled значение CommonButtonStyle->bSingleMaterial ? DynamicSingleMaterialBrush : DisabledBrush
1990   Записывает в NormalStyle.NormalPadding значение ButtonPadding
1991   Записывает в NormalStyle.PressedPadding значение ButtonPadding
1994   Записывает в NormalStyle.PressedSlateSound значение bHasPressedSlateSoundOverride ? PressedSlateSoundOverride : CommonButtonStyle->PressedSlateSound
1995   Записывает в NormalStyle.ClickedSlateSound значение bHasClickedSlateSoundOverride ? ClickedSlateSoundOverride : CommonButtonStyle->ClickedSlateSound
1996   Записывает в NormalStyle.HoveredSlateSound значение bHasHoveredSlateSoundOverride ? HoveredSlateSoundOverride : CommonButtonStyle->HoveredSlateSound
1998   Записывает в SelectedStyle.Normal значение CommonButtonStyle->bSingleMaterial ? DynamicSingleMaterialBrush : CommonButtonStyle->SelectedBase
1999   Записывает в SelectedStyle.Hovered значение CommonButtonStyle->bSingleMaterial ? DynamicSingleMaterialBrush : CommonButtonStyle->SelectedHovered
2000   Записывает в SelectedStyle.Pressed значение CommonButtonStyle->bSingleMaterial ? DynamicSingleMaterialBrush : CommonButtonStyle->SelectedPressed
2001   Записывает в SelectedStyle.Disabled значение CommonButtonStyle->bSingleMaterial ? DynamicSingleMaterialBrush : DisabledBrush
2002   Записывает в SelectedStyle.NormalPadding значение ButtonPadding
2003   Записывает в SelectedStyle.PressedPadding значение ButtonPadding
2005   Записывает в DisabledStyle значение NormalStyle
2012   Если (SelectedPressedSlateSoundOverride.GetResourceObject())
2014     Записывает в SelectedStyle.PressedSlateSound значение SelectedPressedSlateSoundOverride
2016   Иначе
2018     Записывает в SelectedStyle.PressedSlateSound значение bHasPressedSlateSoundOverride || !CommonButtonStyle->SelectedPressedSlateSound ? NormalStyle.PressedSlateSound : CommonButtonStyle->SelectedPressedSlateSound.Sound
2024   Если (SelectedClickedSlateSoundOverride.GetResourceObject())
2026     Записывает в SelectedStyle.ClickedSlateSound значение SelectedClickedSlateSoundOverride
2028   Иначе
2030     Записывает в SelectedStyle.ClickedSlateSound значение bHasClickedSlateSoundOverride || !CommonButtonStyle->SelectedClickedSlateSound ? NormalStyle.ClickedSlateSound : CommonButtonStyle->SelectedClickedSlateSound.Sound
2036   Если (SelectedHoveredSlateSoundOverride.GetResourceObject())
2038     Записывает в SelectedStyle.HoveredSlateSound значение SelectedHoveredSlateSoundOverride
2040   Иначе
2042     Записывает в SelectedStyle.HoveredSlateSound значение bHasHoveredSlateSoundOverride || !CommonButtonStyle->SelectedHoveredSlateSound ? NormalStyle.HoveredSlateSound : CommonButtonStyle->SelectedHoveredSlateSound.Sound
2049   Записывает в LockedStyle значение NormalStyle
2050   Если (CommonButtonStyle->LockedPressedSlateSound || LockedPressedSlateSoundOverride.GetResourceObject())
2052     Записывает в LockedStyle.PressedSlateSound значение LockedPressedSlateSoundOverride.GetResourceObject() ? LockedPressedSlateSoundOverride : CommonButtonStyle->LockedPressedSlateSound.Sound
2058   Если (CommonButtonStyle->LockedClickedSlateSound || LockedClickedSlateSoundOverride.GetResourceObject())
2060     Записывает в LockedStyle.ClickedSlateSound значение LockedClickedSlateSoundOverride.GetResourceObject() ? LockedClickedSlateSoundOverride : CommonButtonStyle->LockedClickedSlateSound.Sound
2066   Если (CommonButtonStyle->LockedHoveredSlateSound || LockedHoveredSlateSoundOverride.GetResourceObject())
2068     Записывает в LockedStyle.HoveredSlateSound значение LockedHoveredSlateSoundOverride.GetResourceObject() ? LockedHoveredSlateSoundOverride : CommonButtonStyle->LockedHoveredSlateSound.Sound
2074   Вызывает SetButtonStyle()
2076   Вызывает RefreshDimensions()
```

<a id="sym-598828"></a>

## UCommonButtonBase::SetButtonStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2080 · function

```
void UCommonButtonBase::SetButtonStyle()
```

AST · строки 2080–2104

```
2082 Если (UButton* ButtonPtr = RootButton.Get())
2084   Объявляет — const FButtonStyle* UseStyle;
2085   Если (bLocked)
2087     Записывает в UseStyle значение &LockedStyle
2089   Иначе
2089     Если (bSelected)
2091       Записывает в UseStyle значение &SelectedStyle
2093     Иначе
2093       Если (bButtonEnabled)
2095         Записывает в UseStyle значение &NormalStyle
2097       Иначе
2099         Записывает в UseStyle значение &DisabledStyle
2101   Вызывает ButtonPtr->SetStyle(*UseStyle)
2102   Вызывает NativeOnCurrentTextStyleChanged()
```

<a id="sym-598829"></a>

## UCommonButtonBase::SetInputActionProgressMaterial

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2106 · function

```
void UCommonButtonBase::SetInputActionProgressMaterial(const FSlateBrush & InProgressMaterialBrush,const FName & InProgressMaterialParam)
```

AST · строки 2106–2112

```
2108 Если (InputActionWidget)
2110   Вызывает InputActionWidget->SetProgressMaterial(InProgressMaterialBrush, InProgressMaterialParam)
```

<a id="sym-598830"></a>

## UCommonButtonBase::SetPressedSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2114 · function

```
void UCommonButtonBase::SetPressedSoundOverride(USoundBase * Sound)
```

AST · строки 2114–2121

```
2116 Если (PressedSlateSoundOverride.GetResourceObject() != Sound)
2118   Вызывает PressedSlateSoundOverride.SetResourceObject(Sound)
2119   Вызывает BuildStyles()
```

<a id="sym-598831"></a>

## UCommonButtonBase::SetClickedSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2123 · function

```
void UCommonButtonBase::SetClickedSoundOverride(USoundBase * Sound)
```

AST · строки 2123–2130

```
2125 Если (ClickedSlateSoundOverride.GetResourceObject() != Sound)
2127   Вызывает ClickedSlateSoundOverride.SetResourceObject(Sound)
2128   Вызывает BuildStyles()
```

<a id="sym-598832"></a>

## UCommonButtonBase::SetHoveredSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2132 · function

```
void UCommonButtonBase::SetHoveredSoundOverride(USoundBase * Sound)
```

AST · строки 2132–2139

```
2134 Если (HoveredSlateSoundOverride.GetResourceObject() != Sound)
2136   Вызывает HoveredSlateSoundOverride.SetResourceObject(Sound)
2137   Вызывает BuildStyles()
```

<a id="sym-598833"></a>

## UCommonButtonBase::SetSelectedPressedSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2141 · function

```
void UCommonButtonBase::SetSelectedPressedSoundOverride(USoundBase * Sound)
```

AST · строки 2141–2148

```
2143 Если (SelectedPressedSlateSoundOverride.GetResourceObject() != Sound)
2145   Вызывает SelectedPressedSlateSoundOverride.SetResourceObject(Sound)
2146   Вызывает BuildStyles()
```

<a id="sym-598834"></a>

## UCommonButtonBase::SetSelectedClickedSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2150 · function

```
void UCommonButtonBase::SetSelectedClickedSoundOverride(USoundBase * Sound)
```

AST · строки 2150–2157

```
2152 Если (SelectedClickedSlateSoundOverride.GetResourceObject() != Sound)
2154   Вызывает SelectedClickedSlateSoundOverride.SetResourceObject(Sound)
2155   Вызывает BuildStyles()
```

<a id="sym-598835"></a>

## UCommonButtonBase::SetSelectedHoveredSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2159 · function

```
void UCommonButtonBase::SetSelectedHoveredSoundOverride(USoundBase * Sound)
```

AST · строки 2159–2166

```
2161 Если (SelectedHoveredSlateSoundOverride.GetResourceObject() != Sound)
2163   Вызывает SelectedHoveredSlateSoundOverride.SetResourceObject(Sound)
2164   Вызывает BuildStyles()
```

<a id="sym-598836"></a>

## UCommonButtonBase::SetLockedPressedSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2168 · function

```
void UCommonButtonBase::SetLockedPressedSoundOverride(USoundBase * Sound)
```

AST · строки 2168–2175

```
2170 Если (LockedPressedSlateSoundOverride.GetResourceObject() != Sound)
2172   Вызывает LockedPressedSlateSoundOverride.SetResourceObject(Sound)
2173   Вызывает BuildStyles()
```

<a id="sym-598837"></a>

## UCommonButtonBase::SetLockedClickedSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2177 · function

```
void UCommonButtonBase::SetLockedClickedSoundOverride(USoundBase * Sound)
```

AST · строки 2177–2184

```
2179 Если (LockedClickedSlateSoundOverride.GetResourceObject() != Sound)
2181   Вызывает LockedClickedSlateSoundOverride.SetResourceObject(Sound)
2182   Вызывает BuildStyles()
```

<a id="sym-598838"></a>

## UCommonButtonBase::SetLockedHoveredSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2186 · function

```
void UCommonButtonBase::SetLockedHoveredSoundOverride(USoundBase * Sound)
```

AST · строки 2186–2193

```
2188 Если (LockedHoveredSlateSoundOverride.GetResourceObject() != Sound)
2190   Вызывает LockedHoveredSlateSoundOverride.SetResourceObject(Sound)
2191   Вызывает BuildStyles()
```

<a id="sym-598839"></a>

## UCommonButtonBase::SetPressedSlateSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2195 · function

```
void UCommonButtonBase::SetPressedSlateSoundOverride(const FSlateSound & InPressedSlateSoundOverride)
```

AST · строки 2195–2203

```
2197 Объявляет — const bool bBuildStyles = InPressedSlateSoundOverride.GetResourceObject() != PressedSlateSoundOverride.GetResourceObject();
2198 Записывает в PressedSlateSoundOverride значение InPressedSlateSoundOverride
2199 Если (bBuildStyles)
2201   Вызывает BuildStyles()
```

<a id="sym-598840"></a>

## UCommonButtonBase::SetClickedSlateSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2205 · function

```
void UCommonButtonBase::SetClickedSlateSoundOverride(const FSlateSound & InClickedSlateSoundOverride)
```

AST · строки 2205–2213

```
2207 Объявляет — const bool bBuildStyles = InClickedSlateSoundOverride.GetResourceObject() != ClickedSlateSoundOverride.GetResourceObject();
2208 Записывает в ClickedSlateSoundOverride значение InClickedSlateSoundOverride
2209 Если (bBuildStyles)
2211   Вызывает BuildStyles()
```

<a id="sym-598841"></a>

## UCommonButtonBase::SetHoveredSlateSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2215 · function

```
void UCommonButtonBase::SetHoveredSlateSoundOverride(const FSlateSound & InHoveredSlateSoundOverride)
```

AST · строки 2215–2223

```
2217 Объявляет — const bool bBuildStyles = InHoveredSlateSoundOverride.GetResourceObject() != HoveredSlateSoundOverride.GetResourceObject();
2218 Записывает в HoveredSlateSoundOverride значение InHoveredSlateSoundOverride
2219 Если (bBuildStyles)
2221   Вызывает BuildStyles()
```

<a id="sym-598842"></a>

## UCommonButtonBase::SetSelectedPressedSlateSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2225 · function

```
void UCommonButtonBase::SetSelectedPressedSlateSoundOverride(const FSlateSound & InSelectedPressedSlateSoundOverride)
```

AST · строки 2225–2233

```
2227 Объявляет — const bool bBuildStyles = InSelectedPressedSlateSoundOverride.GetResourceObject() != SelectedPressedSlateSoundOverride.GetResourceObject();
2228 Записывает в SelectedPressedSlateSoundOverride значение InSelectedPressedSlateSoundOverride
2229 Если (bBuildStyles)
2231   Вызывает BuildStyles()
```

<a id="sym-598843"></a>

## UCommonButtonBase::SetSelectedClickedSlateSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2235 · function

```
void UCommonButtonBase::SetSelectedClickedSlateSoundOverride(const FSlateSound & InSelectedClickedSlateSoundOverride)
```

AST · строки 2235–2243

```
2237 Объявляет — const bool bBuildStyles = InSelectedClickedSlateSoundOverride.GetResourceObject() != SelectedClickedSlateSoundOverride.GetResourceObject();
2238 Записывает в SelectedClickedSlateSoundOverride значение InSelectedClickedSlateSoundOverride
2239 Если (bBuildStyles)
2241   Вызывает BuildStyles()
```

<a id="sym-598844"></a>

## UCommonButtonBase::SetSelectedHoveredSlateSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2245 · function

```
void UCommonButtonBase::SetSelectedHoveredSlateSoundOverride(const FSlateSound & InSelectedHoveredSlateSoundOverride)
```

AST · строки 2245–2253

```
2247 Объявляет — const bool bBuildStyles = InSelectedHoveredSlateSoundOverride.GetResourceObject() != SelectedHoveredSlateSoundOverride.GetResourceObject();
2248 Записывает в SelectedHoveredSlateSoundOverride значение InSelectedHoveredSlateSoundOverride
2249 Если (bBuildStyles)
2251   Вызывает BuildStyles()
```

<a id="sym-598845"></a>

## UCommonButtonBase::SetLockedPressedSlateSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2255 · function

```
void UCommonButtonBase::SetLockedPressedSlateSoundOverride(const FSlateSound & InLockedPressedSlateSoundOverride)
```

AST · строки 2255–2263

```
2257 Объявляет — const bool bBuildStyles = InLockedPressedSlateSoundOverride.GetResourceObject() != LockedPressedSlateSoundOverride.GetResourceObject();
2258 Записывает в LockedPressedSlateSoundOverride значение InLockedPressedSlateSoundOverride
2259 Если (bBuildStyles)
2261   Вызывает BuildStyles()
```

<a id="sym-598846"></a>

## UCommonButtonBase::SetLockedClickedSlateSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2265 · function

```
void UCommonButtonBase::SetLockedClickedSlateSoundOverride(const FSlateSound & InLockedClickedSlateSoundOverride)
```

AST · строки 2265–2273

```
2267 Объявляет — const bool bBuildStyles = InLockedClickedSlateSoundOverride.GetResourceObject() != LockedClickedSlateSoundOverride.GetResourceObject();
2268 Записывает в LockedClickedSlateSoundOverride значение InLockedClickedSlateSoundOverride
2269 Если (bBuildStyles)
2271   Вызывает BuildStyles()
```

<a id="sym-598847"></a>

## UCommonButtonBase::SetLockedHoveredSlateSoundOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2275 · function

```
void UCommonButtonBase::SetLockedHoveredSlateSoundOverride(const FSlateSound & InLockedHoveredSlateSoundOverride)
```

AST · строки 2275–2283

```
2277 Объявляет — const bool bBuildStyles = InLockedHoveredSlateSoundOverride.GetResourceObject() != LockedHoveredSlateSoundOverride.GetResourceObject();
2278 Записывает в LockedHoveredSlateSoundOverride значение InLockedHoveredSlateSoundOverride
2279 Если (bBuildStyles)
2281   Вызывает BuildStyles()
```

<a id="sym-598848"></a>

## UCommonButtonBase::UpdateInputActionWidgetVisibility

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2285 · function

```
void UCommonButtonBase::UpdateInputActionWidgetVisibility()
```

AST · строки 2285–2321

```
2287 Если (InputActionWidget)
2289   Объявляет — bool bHidden = false;
2291   Объявляет — UCommonInputSubsystem* CommonInputSubsystem = GetInputSubsystem();
2293   Если (bHideInputAction)
2295     Записывает в bHidden значение true
2297   Иначе
2297     Если (CommonInputSubsystem && bHideInputActionWithKeyboard && CommonInputSubsystem->GetCurrentInputType() != ECommonInputType::Gamepad)
2299       Записывает в bHidden значение true
2301     Иначе
2301       Если (bSelected)
2303         Если (!bToggleable)
2305           Если (!bDisplayInputActionWhenNotInteractable && !bInteractableWhenSelected)
2307             Записывает в bHidden значение true
2311       Иначе
2313         Если (!bDisplayInputActionWhenNotInteractable && !bInteractionEnabled)
2315           Записывает в bHidden значение true
2319   Вызывает InputActionWidget->SetHidden(bHidden)
```

<a id="sym-598849"></a>

## UCommonButtonBase::EnableButton

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2323 · function

```
void UCommonButtonBase::EnableButton()
```

AST · строки 2323–2343

```
2325 Если (!bButtonEnabled)
2327   Записывает в bButtonEnabled значение true
2328   Если (RootButton.IsValid())
2330     Вызывает RootButton->SetButtonEnabled(true)
2333   Вызывает SetButtonStyle()
2335   Вызывает NativeOnEnabled()
2337   Если (InputActionWidget)
2339     Вызывает UpdateInputActionWidget()
2340     Вызывает InputActionWidget->SetIsEnabled(bButtonEnabled)
```

<a id="sym-598850"></a>

## UCommonButtonBase::DisableButton

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2345 · function

```
void UCommonButtonBase::DisableButton()
```

AST · строки 2345–2365

```
2347 Если (bButtonEnabled)
2349   Записывает в bButtonEnabled значение false
2350   Если (RootButton.IsValid())
2352     Вызывает RootButton->SetButtonEnabled(false)
2355   Вызывает SetButtonStyle()
2357   Вызывает NativeOnDisabled()
2359   Если (InputActionWidget)
2361     Вызывает UpdateInputActionWidget()
2362     Вызывает InputActionWidget->SetIsEnabled(bButtonEnabled)
```

<a id="sym-598851"></a>

## UCommonButtonBase::SetRequiresHold

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2367 · function

```
void UCommonButtonBase::SetRequiresHold(bool bInRequiresHold)
```

AST · строки 2367–2380

```
2369 Объявляет — const bool bPrevRequiresHold = bRequiresHold;
2370 Записывает в bRequiresHold значение bInRequiresHold
2371 Если (const UCommonInputSubsystem* CommonInputSubsystem = GetInputSubsystem())
2373   Вызывает UpdateHoldData(CommonInputSubsystem->GetCurrentInputType())
2376 Если (bPrevRequiresHold != bRequiresHold)
2378   Вызывает BP_OnRequiresHoldChanged()
```

<a id="sym-598852"></a>

## UCommonButtonBase::SetAllowDragDrop

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2382 · function

```
void UCommonButtonBase::SetAllowDragDrop(bool bInAllowDragDrop)
```

AST · строки 2382–2388

```
2384 Если (RootButton.IsValid())
2386   Вызывает RootButton->SetAllowDragDrop(bInAllowDragDrop)
```

<a id="sym-598853"></a>

## UCommonButtonBase::SetIsFocusable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2390 · function

```
void UCommonButtonBase::SetIsFocusable(bool bInIsFocusable)
```

AST · строки 2390–2398

```
2392 Вызывает UUserWidget::SetIsFocusable(bInIsFocusable)
2394 Если (RootButton.IsValid())
2396   Вызывает RootButton->SetButtonFocusable(bInIsFocusable)
```

<a id="sym-598854"></a>

## UCommonButtonBase::GetIsFocusable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2400 · function

```
bool UCommonButtonBase::GetIsFocusable() const
```

Возвращает результат IsFocusable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2400–2403

```
2402 Возвращает IsFocusable()
```

<a id="sym-598855"></a>

## UCommonButtonBase::HandleImplicitFocusLost

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2405 · function

```
void UCommonButtonBase::HandleImplicitFocusLost()
```

AST · строки 2405–2448

```
2412 Если (!bNavigateToNextWidgetOnDisable)
2414   Завершает вызов без значения
2417 Если (GetIsEnabled() && IsVisible())
2419   Завершает вызов без значения
2422 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
2423 Если (!SafeWidget.IsValid() || !RootButton.IsValid())
2425   Завершает вызов без значения
2428 Объявляет — const UCommonButtonBase& ThisRef = *this;
2430 Вызывает FSlateApplication::Get().ForEachUser([SafeWidget, &ThisRef](FSlateUser& User) { if (User.IsWidgetInFocusPath(SafeWidget.ToSharedRef())) { // The SCommonButton child is not disabled, and may be visible, wherein the Owning UCommonButtonBase is disabled. // Using Navigation::Next will first descend the widget hierarchy and focus on the SCommonButton regardless of the outer SObjectWidget state. // To avoid this, use the top level directional navigation from the SObjectWidget level const TArray<EUINavigation> Directions = { EUINavigation::Right, EUINavigation::Down, EUINavigation::Left, EUINavigation::Up }; if (FSlateApplication::Get().NavigateFromWidget(User.GetUserIndex(), SafeWidget, Directions) == EUINavigation::Invalid) { // Fallback if failed to navigate to any other widgets. Reset the focus state if (UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(ThisRef)) { ActionRouter->RefreshActiveRootFocus(); } } } })
```

<a id="sym-598856"></a>

## UCommonButtonBase::HandleImplicitFocusLost::__anon3869ffd00102

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2431 · function

```
UCommonButtonBase::HandleImplicitFocusLost::__anon3869ffd00102(FSlateUser& User)
```

Лямбда AST · строки 2431–2447

```
2430 Захват лямбды — [SafeWidget, &ThisRef]
2432 Если (User.IsWidgetInFocusPath(SafeWidget.ToSharedRef()))
2437   Объявляет — const TArray<EUINavigation> Directions = { EUINavigation::Right, EUINavigation::Down, EUINavigation::Left, EUINavigation::Up };
2438   Если (FSlateApplication::Get().NavigateFromWidget(User.GetUserIndex(), SafeWidget, Directions) == EUINavigation::Invalid)
2441     Если (UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(ThisRef))
2443       Вызывает ActionRouter->RefreshActiveRootFocus()
```

<a id="sym-598857"></a>

## UWidgetLockedStateRegistration::GetStateName

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2450 · function

```
FName UWidgetLockedStateRegistration::GetStateName() const
```

AST · строки 2450–2453

```
2452 Возвращает StateName
```

<a id="sym-598858"></a>

## UWidgetLockedStateRegistration::GetRegisteredWidgetState

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2455 · function

```
bool UWidgetLockedStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

AST · строки 2455–2463

```
2457 Если (const UCommonButtonBase* CommonButton = Cast<UCommonButtonBase>(InWidget))
2459   Возвращает CommonButton->GetLocked()
2462 Возвращает false
```

<a id="sym-598859"></a>

## UWidgetLockedStateRegistration::InitializeStaticBitfields

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonBase.cpp, строка 2465 · function

```
void UWidgetLockedStateRegistration::InitializeStaticBitfields() const
```

AST · строки 2465–2468

```
2467 Записывает в Bit значение FWidgetStateBitfield(GetStateName())
```

<a id="sym-598860"></a>

## SCommonButton::OnMouseButtonDown

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.cpp, строка 14 · function

```
FReply SCommonButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 14–17

```
16 Возвращает IsInteractable() ? SButton::OnMouseButtonDown(MyGeometry, MouseEvent) : FReply::Handled()
```

<a id="sym-598861"></a>

## SCommonButton::OnMouseButtonDoubleClick

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.cpp, строка 19 · function

```
FReply SCommonButton::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 19–48

```
21 Если (!IsInteractable())
23   Возвращает FReply::Handled()
26 Если (OnDoubleClicked.IsBound())
28   Объявляет — FReply Reply = OnDoubleClicked.Execute();
29   Если (Reply.IsEventHandled())
31     Возвращает Reply
41 Объявляет — FReply Reply = OnMouseButtonDown(InMyGeometry, InPointerEvent);
42 Если (Reply.IsEventHandled())
44   Возвращает Reply
47 Возвращает SButton::OnMouseButtonDoubleClick(InMyGeometry, InPointerEvent)
```

<a id="sym-598862"></a>

## SCommonButton::OnMouseButtonUp

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.cpp, строка 50 · function

```
FReply SCommonButton::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 50–69

```
52 Объявляет — FReply Reply = FReply::Handled();
53 Если (!IsInteractable())
55   Если (HasMouseCapture())
59     Вызывает Release()
60     Вызывает Reply.ReleaseMouseCapture()
63 Иначе
65   Записывает в Reply значение SButton::OnMouseButtonUp(MyGeometry, InPointerEvent)
68 Возвращает Reply
```

<a id="sym-598863"></a>

## SCommonButton::OnMouseEnter

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.cpp, строка 71 · function

```
void SCommonButton::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 71–87

```
73 Если (!InPointerEvent.IsTouchEvent())
75   Объявляет — const bool bWasHovered = IsHovered();
77   Записывает в bHovered значение true
78   Вызывает SetHover(bHovered && bIsInteractionEnabled)
79   Вызывает SButton::OnMouseEnter(MyGeometry, InPointerEvent)
82   Если (!bWasHovered && IsHovered())
84     Вызывает ExecuteHoverStateChanged(true)
```

<a id="sym-598864"></a>

## SCommonButton::OnMouseLeave

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.cpp, строка 89 · function

```
void SCommonButton::OnMouseLeave(const FPointerEvent & InPointerEvent)
```

AST · строки 89–112

```
91 Если (InPointerEvent.IsTouchEvent())
93   Если (HasMouseCapture())
95     Вызывает Release()
98 Иначе
100   Объявляет — const bool bWasHovered = IsHovered();
102   Записывает в bHovered значение false
103   Вызывает SetHover(false)
104   Вызывает SButton::OnMouseLeave(InPointerEvent)
107   Если (bWasHovered && !IsHovered())
109     Вызывает ExecuteHoverStateChanged(true)
```

<a id="sym-598865"></a>

## SCommonButton::OnTouchMoved

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.cpp, строка 114 · function

```
FReply SCommonButton::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 114–132

```
116 Объявляет — FReply Reply = FReply::Handled();
118 Если (HasMouseCapture())
120   Если (!MyGeometry.IsUnderLocation(InTouchEvent.GetScreenSpacePosition()))
122     Вызывает Release()
123     Вызывает Reply.ReleaseMouseCapture()
126 Иначе
128   Записывает в Reply значение SButton::OnTouchMoved(MyGeometry, InTouchEvent)
131 Возвращает Reply
```

<a id="sym-598866"></a>

## SCommonButton::OnKeyDown

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.cpp, строка 134 · function

```
FReply SCommonButton::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 134–142

```
136 Если (ICommonUIModule::GetSettings().GetCommonButtonAcceptKeyHandling() == ECommonButtonAcceptKeyHandling::Ignore && FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent) == EUINavigationAction::Accept)
139   Возвращает FReply::Unhandled()
141 Возвращает SButton::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-598867"></a>

## SCommonButton::OnKeyUp

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.cpp, строка 144 · function

```
FReply SCommonButton::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 144–152

```
146 Если (ICommonUIModule::GetSettings().GetCommonButtonAcceptKeyHandling() == ECommonButtonAcceptKeyHandling::Ignore && FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent) == EUINavigationAction::Accept)
149   Возвращает FReply::Unhandled()
151 Возвращает SButton::OnKeyUp(MyGeometry, InKeyEvent)
```

<a id="sym-598868"></a>

## SCommonButton::Press

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.cpp, строка 154 · function

```
void SCommonButton::Press()
```

AST · строки 154–160

```
156 Если (IsInteractable())
158   Вызывает SButton::Press()
```

<a id="sym-598869"></a>

## SCommonButton::SetIsButtonEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.cpp, строка 162 · function

```
void SCommonButton::SetIsButtonEnabled(bool bInIsButtonEnabled)
```

Выполняет присваивание bIsButtonEnabled из bInIsButtonEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–165

```
164 Записывает в bIsButtonEnabled значение bInIsButtonEnabled
```

<a id="sym-598870"></a>

## SCommonButton::SetIsButtonFocusable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.cpp, строка 167 · function

```
void SCommonButton::SetIsButtonFocusable(bool bInIsButtonFocusable)
```

Передаёт управление SetIsFocusable с аргументами bInIsButtonFocusable. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает SetIsFocusable(bInIsButtonFocusable)
```

<a id="sym-598871"></a>

## SCommonButton::SetIsInteractionEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.cpp, строка 172 · function

```
void SCommonButton::SetIsInteractionEnabled(bool bInIsInteractionEnabled)
```

AST · строки 172–190

```
174 Если (bIsInteractionEnabled == bInIsInteractionEnabled)
176   Завершает вызов без значения
179 Объявляет — const bool bWasHovered = IsHovered();
181 Записывает в bIsInteractionEnabled значение bInIsInteractionEnabled
184 Объявляет — const bool bIsHoveredNow = bHovered && bInIsInteractionEnabled;
185 Если (bWasHovered != bIsHoveredNow)
187   Вызывает SetHover(bIsHoveredNow)
188   Вызывает ExecuteHoverStateChanged(false)
```

<a id="sym-598872"></a>

## SCommonButton::IsInteractable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.cpp, строка 192 · function

```
bool SCommonButton::IsInteractable() const
```

AST · строки 192–195

```
194 Возвращает bIsButtonEnabled && bIsInteractionEnabled
```

<a id="sym-598873"></a>

## SCommonButton::OnPaint

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.cpp, строка 197 · function

```
int32 SCommonButton::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 197–201

```
199 Объявляет — bool bEnabled = bParentEnabled && bIsButtonEnabled;
200 Возвращает SButton::OnPaint(Args, AllottedGeometry, MyClippingRect, OutDrawElements, LayerId, InWidgetStyle, bEnabled)
```

<a id="sym-598874"></a>

## SCommonButton::SLATE_BEGIN_ARGS

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 20 · function

```
SCommonButton::SLATE_BEGIN_ARGS(SCommonButton)
```

AST · строки 20–34

```
21 Инициализирует — : _Content() , _HAlign(HAlign_Fill) , _VAlign(VAlign_Fill) , _OnSlateButtonDragDetected() , _OnSlateButtonDragEnter() , _OnSlateButtonDragLeave() , _OnSlateButtonDragOver() , _OnSlateButtonDrop() , _ClickMethod(EButtonClickMethod::DownAndUp) , _TouchMethod(EButtonTouchMethod::DownAndUp) , _PressMethod(EButtonPressMethod::DownAndUp) , _IsFocusable(true) , _IsInteractionEnabled(true)
34 Пустое тело функции.
```

<a id="sym-598875"></a>

## SCommonButton::SLATE_DEFAULT_SLOT

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 35 · function

```
SCommonButton::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 35–94

```
62 Записывает в OnDoubleClicked значение InArgs._OnDoubleClicked
64 Вызывает SButton::Construct(SButton::FArguments() .ButtonStyle(InArgs._ButtonStyle) .HAlign(InArgs._HAlign) .VAlign(InArgs._VAlign) .OnSlateButtonDragDetected(InArgs._OnSlateButtonDragDetected) .OnSlateButtonDragOver(InArgs._OnSlateButtonDragOver) .OnSlateButtonDragEnter(InArgs._OnSlateButtonDragEnter) .OnSlateButtonDragLeave(InArgs._OnSlateButtonDragLeave) .OnSlateButtonDrop(InArgs._OnSlateButtonDrop) .ClickMethod(InArgs._ClickMethod) .TouchMethod(InArgs._TouchMethod) .PressMethod(InArgs._PressMethod) .OnClicked(InArgs._OnClicked) .OnPressed(InArgs._OnPressed) .OnReleased(InArgs._OnReleased) .IsFocusable(InArgs._IsFocusable) .OnReceivedFocus(InArgs._OnReceivedFocus) .OnLostFocus(InArgs._OnLostFocus) .Content() [ InArgs._Content.Widget ])
87 Вызывает SetCanTick(false)
89 Вызывает SetHover(false)
91 Записывает в bIsButtonEnabled значение InArgs._IsButtonEnabled
92 Записывает в bIsInteractionEnabled значение InArgs._IsInteractionEnabled
93 Записывает в bHovered значение false
```

<a id="sym-598876"></a>

## SCommonButton::OnMouseButtonDown

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 96 · prototype

```
UE_API FReply SCommonButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598860)

<a id="sym-598877"></a>

## SCommonButton::OnMouseButtonDoubleClick

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 98 · prototype

```
UE_API FReply SCommonButton::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598861)

<a id="sym-598878"></a>

## SCommonButton::OnMouseButtonUp

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 100 · prototype

```
UE_API FReply SCommonButton::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598862)

<a id="sym-598879"></a>

## SCommonButton::OnMouseEnter

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 102 · prototype

```
UE_API void SCommonButton::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598863)

<a id="sym-598880"></a>

## SCommonButton::OnMouseLeave

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 104 · prototype

```
UE_API void SCommonButton::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598864)

<a id="sym-598881"></a>

## SCommonButton::OnTouchMoved

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 106 · prototype

```
UE_API FReply SCommonButton::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598865)

<a id="sym-598882"></a>

## SCommonButton::OnKeyDown

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 108 · prototype

```
UE_API FReply SCommonButton::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598866)

<a id="sym-598883"></a>

## SCommonButton::OnKeyUp

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 110 · prototype

```
UE_API FReply SCommonButton::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598867)

<a id="sym-598884"></a>

## SCommonButton::SetIsButtonEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 112 · prototype

```
UE_API void SCommonButton::SetIsButtonEnabled(bool bInIsButtonEnabled)
```

[Разбор связанной реализации](symbols-0599.md#sym-598869)

<a id="sym-598885"></a>

## SCommonButton::SetIsButtonFocusable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 114 · prototype

```
UE_API void SCommonButton::SetIsButtonFocusable(bool bInIsButtonFocusable)
```

[Разбор связанной реализации](symbols-0599.md#sym-598870)

<a id="sym-598886"></a>

## SCommonButton::SetIsInteractionEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 116 · prototype

```
UE_API void SCommonButton::SetIsInteractionEnabled(bool bInIsInteractionEnabled)
```

[Разбор связанной реализации](symbols-0599.md#sym-598871)

<a id="sym-598887"></a>

## SCommonButton::IsInteractable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 118 · prototype

```
UE_API bool SCommonButton::IsInteractable() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598872)

<a id="sym-598888"></a>

## SCommonButton::OnPaint

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 120 · prototype

```
UE_API int32 SCommonButton::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598873)

<a id="sym-598889"></a>

## SCommonButton::Press

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonButtonTypes.h, строка 124 · prototype

```
UE_API void SCommonButton::Press()
```

[Разбор связанной реализации](symbols-0599.md#sym-598868)

Комментарий исходника

```
Press the button
```

<a id="sym-598890"></a>

## SCustomNavBorder::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonCustomNavigation.cpp, строка 17 · prototype

```
SCustomNavBorder::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnSimpleNavigationEvent,EUINavigation)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnSimpleNavigationEvent,EUINavigation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-598891"></a>

## SCustomNavBorder::SLATE_BEGIN_ARGS

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonCustomNavigation.cpp, строка 19 · function

```
SCustomNavBorder::SLATE_BEGIN_ARGS(SCustomNavBorder)
```

AST · строки 19–21

```
20 Инициализирует — : _Content()
21 Пустое тело функции.
```

<a id="sym-598892"></a>

## SCustomNavBorder::SLATE_DEFAULT_SLOT

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonCustomNavigation.cpp, строка 22 · function

```
SCustomNavBorder::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 22–45

```
28 Вызывает SBorder::Construct(SBorder::FArguments() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0) .Content() [ InArgs._Content.Widget ])
37 Записывает в OnHandleNavigation значение InArgs._OnHandleNavigation
39 Ветка препроцессора — #if UE_WITH_SLATE_SIMULATEDNAVIGATIONMETADATA
40   Если (OnHandleNavigation.IsBound())
42     Вызывает AddMetadata(MakeShared<FSimulatedNavigationMetaData>(EUINavigationRule::Explicit))
```

<a id="sym-598893"></a>

## SCustomNavBorder::OnNavigation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonCustomNavigation.cpp, строка 49 · function

```
FNavigationReply SCustomNavBorder::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 49–60

```
51 Если (OnHandleNavigation.IsBound())
53   Если (OnHandleNavigation.Execute(InNavigationEvent.GetNavigationType()))
56     Возвращает FNavigationReply::Explicit(nullptr)
59 Возвращает FNavigationReply::Escape()
```

<a id="sym-598894"></a>

## UCommonCustomNavigation::UCommonCustomNavigation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonCustomNavigation.cpp, строка 65 · function

```
UCommonCustomNavigation::UCommonCustomNavigation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 65–69

```
66 Инициализирует — : Super(ObjectInitializer)
68 Вызывает SetPadding(FMargin(0.f))
```

<a id="sym-598895"></a>

## UCommonCustomNavigation::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonCustomNavigation.cpp, строка 71 · function

```
TSharedRef<SWidget> UCommonCustomNavigation::RebuildWidget()
```

AST · строки 71–82

```
73 Записывает в MyBorder значение SNew(SCustomNavBorder) .OnHandleNavigation(BIND_UOBJECT_DELEGATE(SCustomNavBorder::FOnSimpleNavigationEvent, OnNavigation))
76 Если (GetChildrenCount() > 0)
78   Вызывает Cast<UBorderSlot>(GetContentSlot())->BuildSlot(MyBorder.ToSharedRef())
81 Возвращает MyBorder.ToSharedRef()
```

<a id="sym-598896"></a>

## UCommonCustomNavigation::OnNavigation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonCustomNavigation.cpp, строка 84 · function

```
bool UCommonCustomNavigation::OnNavigation(EUINavigation NavigationType)
```

AST · строки 84–93

```
86 Если (OnNavigationEvent.IsBound())
88   Возвращает OnNavigationEvent.Execute(NavigationType)
92 Возвращает false
```

<a id="sym-598897"></a>

## UCommonCustomNavigation::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonCustomNavigation.cpp, строка 96 · function

```
const FText UCommonCustomNavigation::GetPaletteCategory()
```

AST · строки 96–99

```
98 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-598898"></a>

## FCommonCustomVersion::FCommonCustomVersion

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonCustomVersion.h, строка 28 · function

```
FCommonCustomVersion::FCommonCustomVersion()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-598899"></a>

## UCommonDateTimeTextBlock::UCommonDateTimeTextBlock

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonDateTimeTextBlock.cpp, строка 13 · function

```
UCommonDateTimeTextBlock::UCommonDateTimeTextBlock(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer) , LastDaysCount(-1) , LastHoursCount(-1) , bUseCountdownCompletionText(false)
18 Пустое тело функции.
```

<a id="sym-598900"></a>

## UCommonDateTimeTextBlock::TimerTick

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonDateTimeTextBlock.cpp, строка 21 · function

```
void UCommonDateTimeTextBlock::TimerTick()
```

Передаёт управление UpdateUnderlyingText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает UpdateUnderlyingText()
```

<a id="sym-598901"></a>

## UCommonDateTimeTextBlock::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonDateTimeTextBlock.cpp, строка 27 · function

```
const FText UCommonDateTimeTextBlock::GetPaletteCategory()
```

AST · строки 27–30

```
29 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-598902"></a>

## UCommonDateTimeTextBlock::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonDateTimeTextBlock.cpp, строка 33 · function

```
void UCommonDateTimeTextBlock::SynchronizeProperties()
```

AST · строки 33–38

```
35 Вызывает UpdateUnderlyingText()
37 Вызывает Super::SynchronizeProperties()
```

<a id="sym-598903"></a>

## UCommonDateTimeTextBlock::SetDateTimeValue

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonDateTimeTextBlock.cpp, строка 40 · function

```
void UCommonDateTimeTextBlock::SetDateTimeValue(const FDateTime InDateTime,bool InShowAsCountdown,float InRefreshDelay)
```

AST · строки 40–61

```
42 Объявляет — UWorld* const World = GetWorld();
43 Если (ensure(World))
45   Если (TimerTickHandle.IsValid())
47     Вызывает World->GetTimerManager().ClearTimer(TimerTickHandle)
50   Записывает в DateTime значение InDateTime
51   Записывает в bShowAsCountdown значение InShowAsCountdown
53   Если (bShowAsCountdown)
55     Записывает в LastTimerTickTime значение World->GetTimeSeconds()
56     Вызывает World->GetTimerManager().SetTimer(TimerTickHandle, this, &ThisClass::TimerTick, InRefreshDelay, true)
59   Вызывает UpdateUnderlyingText()
```

<a id="sym-598904"></a>

## UCommonDateTimeTextBlock::SetTimespanValue

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonDateTimeTextBlock.cpp, строка 63 · function

```
void UCommonDateTimeTextBlock::SetTimespanValue(const FTimespan InTimespan)
```

AST · строки 63–66

```
65 Вызывает SetDateTimeValue(GetTimespanStartingTime() + InTimespan, true)
```

<a id="sym-598905"></a>

## UCommonDateTimeTextBlock::SetCountDownCompletionText

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonDateTimeTextBlock.cpp, строка 68 · function

```
void UCommonDateTimeTextBlock::SetCountDownCompletionText(const FText InCompletionText)
```

AST · строки 68–73

```
70 Записывает в bUseCountdownCompletionText значение true
71 Записывает в CountdownCompletionText значение InCompletionText
72 Вызывает UpdateUnderlyingText()
```

<a id="sym-598906"></a>

## UCommonDateTimeTextBlock::GetDateTime

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonDateTimeTextBlock.cpp, строка 75 · function

```
FDateTime UCommonDateTimeTextBlock::GetDateTime() const
```

AST · строки 75–78

```
77 Возвращает DateTime
```

<a id="sym-598907"></a>

## UCommonDateTimeTextBlock::UpdateUnderlyingText

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonDateTimeTextBlock.cpp, строка 80 · function

```
void UCommonDateTimeTextBlock::UpdateUnderlyingText()
```

AST · строки 80–123

```
82 Вызывает SCOPE_CYCLE_COUNTER(STAT_CommonDateTimeTextBlock_UpdateUnderlyingText)
84 Объявляет — TOptional<FText> TextToSet = TOptional<FText>();
85 Если (bShowAsCountdown)
87   Объявляет — FTimespan Remaining = DateTime - GetTimespanStartingTime();
88   Если (TimerTickHandle.IsValid() && ShouldClearTimer(Remaining))
90     Объявляет — UWorld* const World = GetWorld();
91     Если (World)
93       Вызывает World->GetTimerManager().ClearTimer(TimerTickHandle)
97   Если (Remaining.GetTotalSeconds() < 1.0)
99     Вызывает OnTimeCountDownCompletion().Broadcast()
101     Если (bUseCountdownCompletionText)
103       Записывает в TextToSet значение CountdownCompletionText
106   Иначе
108     Записывает в TextToSet значение FormatTimespan(Remaining)
111   Записывает в LastDaysCount значение Remaining.GetDays()
112   Записывает в LastHoursCount значение Remaining.GetHours()
114 Иначе
116   Записывает в TextToSet значение FormatDateTime(DateTime)
119 Если (TextToSet.IsSet())
121   Вызывает SetText(TextToSet.GetValue())
```

<a id="sym-598908"></a>

## UCommonDateTimeTextBlock::GetTimespanStartingTime

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonDateTimeTextBlock.cpp, строка 125 · function

```
FDateTime UCommonDateTimeTextBlock::GetTimespanStartingTime() const
```

Возвращает результат FDateTime::Now без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает FDateTime::Now()
```

<a id="sym-598909"></a>

## UCommonDateTimeTextBlock::ShouldClearTimer

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonDateTimeTextBlock.cpp, строка 130 · function

```
bool UCommonDateTimeTextBlock::ShouldClearTimer(const FTimespan & TimeRemaining) const
```

AST · строки 130–133

```
132 Возвращает TimeRemaining.GetTotalSeconds() < 1.0
```

<a id="sym-598910"></a>

## UCommonDateTimeTextBlock::FormatTimespan

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonDateTimeTextBlock.cpp, строка 135 · function

```
TOptional<FText> UCommonDateTimeTextBlock::FormatTimespan(const FTimespan & InTimespan) const
```

AST · строки 135–192

```
137 Объявляет — TOptional<FText> TextToSet = TOptional<FText>();
139 Если (CustomTimespanFormat.IsEmpty())
141   Если (InTimespan.GetTotalSeconds() < 1.0)
143     Записывает в TextToSet значение FText::AsTimespan(InTimespan)
145   Иначе
147     Объявляет — const int32 NewDaysCount = InTimespan.GetDays();
148     Если (NewDaysCount > 2)
150       Если (NewDaysCount != GetLastDaysCount())
152         Объявляет — FText TimespanFormatPattern = NSLOCTEXT("CommonDateTimeTextBlock", "DaysFormatText", "{Days} {Days}|plural(one=Day, other=Days)");
153         Объявляет — FFormatNamedArguments TimeArguments;
154         Вызывает TimeArguments.Add(TEXT("Days"), NewDaysCount)
155         Записывает в TextToSet значение FText::Format(TimespanFormatPattern, TimeArguments)
158     Иначе
160       Объявляет — const int32 NewHoursCount = (int32)InTimespan.GetTotalHours();
161       Если (NewHoursCount > 12)
163         Если (NewHoursCount != GetLastHoursCount())
165           Объявляет — FText TimespanFormatPattern = NSLOCTEXT("CommonDateTimeTextBlock", "HoursFormatText", "{Hours} {Hours}|plural(one=Hour, other=Hours)");
166           Объявляет — FFormatNamedArguments TimeArguments;
167           Вызывает TimeArguments.Add(TEXT("Hours"), NewHoursCount)
168           Записывает в TextToSet значение FText::Format(TimespanFormatPattern, TimeArguments)
171       Иначе
173         Записывает в TextToSet значение FText::AsTimespan(InTimespan)
178 Иначе
180   Объявляет — FNumberFormattingOptions NumberFormatOptions;
181   Записывает в NumberFormatOptions.MinimumIntegralDigits значение bCustomTimespanLeadingZeros ? 2 : 1
183   Объявляет — FFormatNamedArguments TimeArguments;
184   Вызывает TimeArguments.Add(TEXT("Days"), FText::AsNumber(InTimespan.GetDays(), &NumberFormatOptions))
185   Вызывает TimeArguments.Add(TEXT("Hours"), FText::AsNumber(InTimespan.GetHours(), &NumberFormatOptions))
186   Вызывает TimeArguments.Add(TEXT("Minutes"), FText::AsNumber(InTimespan.GetMinutes(), &NumberFormatOptions))
187   Вызывает TimeArguments.Add(TEXT("Seconds"), FText::AsNumber(InTimespan.GetSeconds(), &NumberFormatOptions))
188   Записывает в TextToSet значение FText::Format(CustomTimespanFormat, TimeArguments)
191 Возвращает TextToSet
```

<a id="sym-598911"></a>

## UCommonDateTimeTextBlock::FormatDateTime

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonDateTimeTextBlock.cpp, строка 194 · function

```
TOptional<FText> UCommonDateTimeTextBlock::FormatDateTime(const FDateTime & InDateTime) const
```

Возвращает результат FText::AsDateTime с аргументами InDateTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает FText::AsDateTime(InDateTime)
```

<a id="sym-598912"></a>

## UCommonGameViewportClient::UCommonGameViewportClient

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonGameViewportClient.cpp, строка 22 · function

```
UCommonGameViewportClient::UCommonGameViewportClient(FVTableHelper & Helper)
```

AST · строки 22–24

```
22 Инициализирует — : Super(Helper)
23 Пустое тело функции.
```

<a id="sym-598913"></a>

## UCommonGameViewportClient::InputKey

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonGameViewportClient.cpp, строка 26 · function

```
bool UCommonGameViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

AST с фрагментами · строки 26–62

```
28 Объявляет — FInputKeyEventArgs EventArgs = InEventArgs;
30 Если (IsKeyPriorityAboveUI(EventArgs))
32   Возвращает true
36 Если (OnOverrideInputKey().IsBound())
38   Если (OnOverrideInputKey().Execute(EventArgs))
40     Возвращает true
45 Ветка препроцессора — #if ALLOW_CONSOLE
46   Если (ViewportConsole && !ViewportConsole->ConsoleState.IsEqual(NAME_Typing) && !ViewportConsole->ConsoleState.IsEqual(NAME_Open))
46     Операция — 
49 Объявляет — FReply Result = FReply::Unhandled();
50 Если (!OnRerouteInput().ExecuteIfBound(EventArgs.InputDevice, EventArgs.Key, EventArgs.Event, Result))
52   Вызывает HandleRerouteInput(EventArgs.InputDevice, EventArgs.Key, EventArgs.Event, Result)
55 Если (Result.IsEventHandled())
57   Возвращает true
61 Возвращает Super::InputKey(EventArgs)
```

<a id="sym-598914"></a>

## UCommonGameViewportClient::InputAxis

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonGameViewportClient.cpp, строка 64 · function

```
bool UCommonGameViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

AST · строки 64–78

```
66 Объявляет — FReply RerouteResult = FReply::Unhandled();
68 Если (!OnRerouteAxis().ExecuteIfBound(Args.InputDevice, Args.Key, Args.AmountDepressed, RerouteResult))
70   Вызывает HandleRerouteAxis(Args.InputDevice, Args.Key, Args.AmountDepressed, RerouteResult)
73 Если (RerouteResult.IsEventHandled())
75   Возвращает true
77 Возвращает Super::InputAxis(Args)
```

<a id="sym-598915"></a>

## UCommonGameViewportClient::InputTouch

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonGameViewportClient.cpp, строка 80 · function

```
bool UCommonGameViewportClient::InputTouch(FViewport * const InViewport,const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint64 Timestamp)
```

AST с фрагментами · строки 80–104

```
83 Ветка препроцессора — #if ALLOW_CONSOLE
84   Если (ViewportConsole != nullptr && (ViewportConsole->ConsoleState != NAME_Typing) && (ViewportConsole->ConsoleState != NAME_Open))
87     Объявляет — FReply Result = FReply::Unhandled();
89     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!GetRerouteTouchDelegate().ExecuteIfBound(TouchId, Type, TouchLocation, Result) && !OnRerouteTouchInput().ExecuteIfBound(TouchId.GetDeviceId(), TouchId.GetIndex(), Type, TouchLocation, Result))
93     Вызывает HandleRerouteTouch(TouchId, Type, TouchLocation, Result)
95     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Result.IsEventHandled())
99     Возвращает true
103   Возвращает Super::InputTouch(InViewport, TouchId, Type, TouchLocation, Force, Timestamp)
```

<a id="sym-598916"></a>

## UCommonGameViewportClient::MouseMove

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonGameViewportClient.cpp, строка 106 · function

```
void UCommonGameViewportClient::MouseMove(FViewport * InViewport,int32 X,int32 Y)
```

AST · строки 106–112

```
108 Если (ViewportConsole)
110   Вызывает ViewportConsole->MouseMove(InViewport, X, Y)
```

<a id="sym-598917"></a>

## UCommonGameViewportClient::CapturedMouseMove

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonGameViewportClient.cpp, строка 114 · function

```
void UCommonGameViewportClient::CapturedMouseMove(FViewport * InViewport,int32 X,int32 Y)
```

AST · строки 114–120

```
116 Если (ViewportConsole)
118   Вызывает ViewportConsole->CapturedMouseMove(InViewport, X, Y)
```

<a id="sym-598918"></a>

## UCommonGameViewportClient::HandleRerouteInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonGameViewportClient.cpp, строка 122 · function

```
void UCommonGameViewportClient::HandleRerouteInput(FInputDeviceId DeviceId,FKey Key,EInputEvent EventType,FReply & Reply)
```

AST · строки 122–147

```
124 Объявляет — FPlatformUserId OwningPlatformUser = IPlatformInputDeviceMapper::Get().GetUserForInputDevice(DeviceId);
125 Объявляет — ULocalPlayer* LocalPlayer = GameInstance->FindLocalPlayerFromPlatformUserId(OwningPlatformUser);
126 Записывает в Reply значение FReply::Unhandled()
128 Если (LocalPlayer)
130   Объявляет — UCommonUIActionRouterBase* ActionRouter = LocalPlayer->GetSubsystem<UCommonUIActionRouterBase>();
131   Если (ensure(ActionRouter))
133     Объявляет — ERouteUIInputResult InputResult = ActionRouter->ProcessInput(Key, EventType);
134     Если (InputResult == ERouteUIInputResult::BlockGameInput)
137       Записывает в Reply значение FReply::Handled()
139       Вызывает OnRerouteBlockedInput().ExecuteIfBound(DeviceId, Key, EventType, Reply)
141     Иначе
141       Если (InputResult == ERouteUIInputResult::Handled)
143         Записывает в Reply значение FReply::Handled()
```

<a id="sym-598919"></a>

## UCommonGameViewportClient::HandleRerouteAxis

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonGameViewportClient.cpp, строка 149 · function

```
void UCommonGameViewportClient::HandleRerouteAxis(FInputDeviceId DeviceId,FKey Key,float Delta,FReply & Reply)
```

AST · строки 149–169

```
152 Объявляет — FPlatformUserId OwningPlatformUser = IPlatformInputDeviceMapper::Get().GetUserForInputDevice(DeviceId);
153 Объявляет — ULocalPlayer* LocalPlayer = GameInstance->FindLocalPlayerFromPlatformUserId(OwningPlatformUser);
155 Записывает в Reply значение FReply::Unhandled()
157 Если (LocalPlayer)
159   Объявляет — UCommonUIActionRouterBase* ActionRouter = LocalPlayer->GetSubsystem<UCommonUIActionRouterBase>();
160   Если (ensure(ActionRouter))
163     Если (!ActionRouter->CanProcessNormalGameInput())
165       Записывает в Reply значение FReply::Handled()
```

<a id="sym-598920"></a>

## UCommonGameViewportClient::HandleRerouteTouch

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonGameViewportClient.cpp, строка 172 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UCommonGameViewportClient::HandleRerouteTouch(FInputDeviceId DeviceId,uint32 TouchId,ETouchType::Type TouchType,const FVector2D & TouchLocation,FReply & Reply)
```

AST · строки 172–175

```
174 Возвращает HandleRerouteTouch(FTouchId(DeviceId, static_cast<ETouchIndex::Type>(TouchId)), TouchType, TouchLocation, Reply)
```

<a id="sym-598921"></a>

## UCommonGameViewportClient::HandleRerouteTouch

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonGameViewportClient.cpp, строка 178 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UCommonGameViewportClient::HandleRerouteTouch(FTouchId TouchId,ETouchType::Type TouchType,const FVector2D & TouchLocation,FReply & Reply)
```

AST · строки 178–212

```
180 Объявляет — ULocalPlayer* LocalPlayer = GameInstance->FindLocalPlayerFromDeviceId(TouchId.GetDeviceId());
181 Записывает в Reply значение FReply::Unhandled()
183 Если (LocalPlayer && TouchId.GetIndex() < EKeys::NUM_TOUCH_KEYS)
185   Объявляет — FKey KeyPressed = EKeys::TouchKeys[TouchId.GetIndex()];
186   Если (KeyPressed.IsValid())
188     Объявляет — UCommonUIActionRouterBase* ActionRouter = LocalPlayer->GetSubsystem<UCommonUIActionRouterBase>();
189     Если (ensure(ActionRouter))
191       Объявляет — EInputEvent SimilarInputEvent = IE_MAX;
192       Выбор ветви — switch (TouchType)
194         Ветка ETouchType::Began
195           Записывает в SimilarInputEvent значение IE_Pressed
196           Выходит из ближайшего цикла или switch — break;
197         Ветка ETouchType::Ended
198           Записывает в SimilarInputEvent значение IE_Released
199           Выходит из ближайшего цикла или switch — break;
200         Ветка default
201           Записывает в SimilarInputEvent значение IE_Repeat
202           Выходит из ближайшего цикла или switch — break;
205       Если (ActionRouter->ProcessInput(KeyPressed, SimilarInputEvent) != ERouteUIInputResult::Unhandled)
207         Записывает в Reply значение FReply::Handled()
```

<a id="sym-598922"></a>

## UCommonGameViewportClient::IsKeyPriorityAboveUI

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonGameViewportClient.cpp, строка 214 · function

```
bool UCommonGameViewportClient::IsKeyPriorityAboveUI(const FInputKeyEventArgs & EventArgs)
```

AST · строки 214–231

```
216 Ветка препроцессора — #if ALLOW_CONSOLE
218   Если (ViewportConsole && ViewportConsole->InputKey(EventArgs.InputDevice, EventArgs.Key, EventArgs.Event, EventArgs.AmountDepressed, EventArgs.IsGamepad()))
220     Возвращает true
225 Если (TryToggleFullscreenOnInputKey(EventArgs.Key, EventArgs.Event))
227   Возвращает true
230 Возвращает false
```

<a id="sym-598923"></a>

## UCommonGameViewportClient::MapCursor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonGameViewportClient.cpp, строка 233 · function

```
TOptional<TSharedRef<SWidget>> UCommonGameViewportClient::MapCursor(FViewport * InViewport,const FCursorReply & CursorReply)
```

AST · строки 233–243

```
238 Если (bUseVirtualPointerCursor && CursorReply.GetCursorType() != EMouseCursor::None)
240   Возвращает Super::MapCursor(InViewport, FCursorReply::Cursor(EMouseCursor::Custom))
242 Возвращает Super::MapCursor(InViewport, CursorReply)
```

<a id="sym-598924"></a>

## UCommonHardwareVisibilityBorder::UCommonHardwareVisibilityBorder

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonHardwareVisibilityBorder.cpp, строка 12 · function

```
UCommonHardwareVisibilityBorder::UCommonHardwareVisibilityBorder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–18

```
13 Инициализирует — : Super(ObjectInitializer) , VisibleType(ESlateVisibility::SelfHitTestInvisible) , HiddenType(ESlateVisibility::Collapsed)
17 Вызывает SetPadding(FMargin(0.f,0.f,0.f,0.f))
```

<a id="sym-598925"></a>

## UCommonHardwareVisibilityBorder::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonHardwareVisibilityBorder.cpp, строка 20 · function

```
void UCommonHardwareVisibilityBorder::OnWidgetRebuilt()
```

AST · строки 20–25

```
22 Вызывает Super::OnWidgetRebuilt()
23 Вызывает UpdateVisibility()
24 Вызывает ListenToInputMethodChanged()
```

<a id="sym-598926"></a>

## UCommonHardwareVisibilityBorder::UpdateVisibility

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonHardwareVisibilityBorder.cpp, строка 27 · function

```
void UCommonHardwareVisibilityBorder::UpdateVisibility(UCommonUIVisibilitySubsystem * VisSystem)
```

AST · строки 27–52

```
29 Если (!IsDesignTime())
31   Объявляет — bool bVisibleForFeatures = true;
33   Если (!VisibilityQuery.IsEmpty())
35     Объявляет — const UCommonUIVisibilitySubsystem* CommonInputSubsystem = VisSystem ? VisSystem : UCommonUIVisibilitySubsystem::Get(GetOwningLocalPlayer());
36     Если (CommonInputSubsystem)
38       Записывает в bVisibleForFeatures значение VisibilityQuery.Matches(CommonInputSubsystem->GetVisibilityTags())
40     Иначе
42       Вызывает UE_LOGF(LogCommonUI, Verbose, "[%ls] -> ULocalPlayer not available, using PlatformTraits instead", *GetName())
45       Объявляет — const FGameplayTagContainer& HardwareTags = ICommonUIModule::GetSettings().GetPlatformTraits();
46       Записывает в bVisibleForFeatures значение VisibilityQuery.Matches(HardwareTags)
50   Вызывает SetVisibility(bVisibleForFeatures ? VisibleType : HiddenType)
```

<a id="sym-598927"></a>

## UCommonHardwareVisibilityBorder::ListenToInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonHardwareVisibilityBorder.cpp, строка 54 · function

```
void UCommonHardwareVisibilityBorder::ListenToInputMethodChanged()
```

AST · строки 54–66

```
56 Если (IsDesignTime())
58   Завершает вызов без значения
61 Если (UCommonUIVisibilitySubsystem* CommonInputSubsystem = UCommonUIVisibilitySubsystem::Get(GetOwningLocalPlayer()))
63   Вызывает CommonInputSubsystem->OnVisibilityTagsChanged.RemoveAll(this)
64   Вызывает CommonInputSubsystem->OnVisibilityTagsChanged.AddUObject(this, &ThisClass::HandleInputMethodChanged)
```

<a id="sym-598928"></a>

## UCommonHardwareVisibilityBorder::HandleInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonHardwareVisibilityBorder.cpp, строка 68 · function

```
void UCommonHardwareVisibilityBorder::HandleInputMethodChanged(UCommonUIVisibilitySubsystem * VisSystem)
```

Передаёт управление UpdateVisibility с аргументами VisSystem. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает UpdateVisibility(VisSystem)
```

<a id="sym-598929"></a>

## UCommonHierarchicalScrollBox::UCommonHierarchicalScrollBox

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonHierarchicalScrollBox.cpp, строка 12 · function

```
UCommonHierarchicalScrollBox::UCommonHierarchicalScrollBox(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer)
15 Вызывает SetAnimateWheelScrolling(true)
```

<a id="sym-598930"></a>

## UCommonHierarchicalScrollBox::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonHierarchicalScrollBox.cpp, строка 18 · function

```
TSharedRef<SWidget> UCommonHierarchicalScrollBox::RebuildWidget()
```

AST · строки 18–40

```
20 Записывает в MyScrollBox значение SNew(SCommonHierarchicalScrollBox) .Style(&GetWidgetStyle()) .ScrollBarStyle(&GetWidgetBarStyle()) .Orientation(GetOrientation()) .ConsumeMouseWheel(GetConsumeMouseWheel()) .NavigationDestination(GetNavigationDestination()) .NavigationScrollPadding(GetNavigationScrollPadding()) .OnUserScrolled(BIND_UOBJECT_DELEGATE(FOnUserScrolled, SlateHandleUserScrolled)) .AnimateWheelScrolling(IsAnimateWheelScrolling())
30 Перебор — for ( UPanelSlot* PanelSlot : Slots )
32   Если ( UScrollBoxSlot* TypedSlot = Cast<UScrollBoxSlot>(PanelSlot) )
34     Записывает в TypedSlot->Parent значение this
35     Вызывает TypedSlot->BuildSlot(MyScrollBox.ToSharedRef())
39 Возвращает MyScrollBox.ToSharedRef()
```

<a id="sym-598931"></a>

## UCommonLazyImage::UCommonLazyImage

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 19 · function

```
UCommonLazyImage::UCommonLazyImage(const FObjectInitializer & Initializer)
```

AST · строки 19–24

```
20 Инициализирует — : Super(Initializer)
22 Записывает в LoadingBackgroundBrush.DrawAs значение ESlateBrushDrawType::NoDrawType
23 Записывает в LoadingThrobberBrush.DrawAs значение ESlateBrushDrawType::NoDrawType
```

<a id="sym-598932"></a>

## UCommonLazyImage::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 26 · function

```
TSharedRef<SWidget> UCommonLazyImage::RebuildWidget()
```

AST · строки 26–43

```
28 Записывает в MyLoadGuard значение SNew(SLoadGuard) .Throbber(LoadingThrobberBrush.DrawAs != ESlateBrushDrawType::NoDrawType ? SNew(SImage).Image(&LoadingThrobberBrush) : TSharedPtr<SWidget>(nullptr)) .GuardBackgroundBrush(&LoadingBackgroundBrush) .OnLoadingStateChanged_UObject(this, &UCommonLazyImage::HandleLoadGuardStateChanged) [ RebuildImageWidget() ]
36 Если (ensure(MyImage))
39   Вызывает MyImage->SetVisibility(EVisibility::SelfHitTestInvisible)
42 Возвращает MyLoadGuard.ToSharedRef()
```

<a id="sym-598933"></a>

## UCommonLazyImage::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 45 · function

```
void UCommonLazyImage::OnWidgetRebuilt()
```

AST · строки 45–50

```
47 Вызывает Super::OnWidgetRebuilt()
49 Вызывает SetIsLoading(StreamingHandle.IsValid() && StreamingHandle->IsLoadingInProgress())
```

<a id="sym-598934"></a>

## UCommonLazyImage::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 52 · function

```
void UCommonLazyImage::SynchronizeProperties()
```

AST · строки 52–67

```
54 Вызывает Super::SynchronizeProperties()
56 Если (MyLoadGuard.IsValid())
58   Вызывает MyLoadGuard->SetThrobber(LoadingThrobberBrush.DrawAs != ESlateBrushDrawType::NoDrawType ? SNew(SImage).Image(&LoadingThrobberBrush) : TSharedPtr<SWidget>(nullptr))
61 Ветка препроцессора — #if WITH_EDITOR
62   Если (IsDesignTime())
64     Вызывает SetIsLoading(bShowLoading)
```

<a id="sym-598935"></a>

## UCommonLazyImage::CancelImageStreaming

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 69 · function

```
void UCommonLazyImage::CancelImageStreaming()
```

AST · строки 69–74

```
71 Вызывает Super::CancelImageStreaming()
73 Вызывает SetIsLoading(false)
```

<a id="sym-598936"></a>

## UCommonLazyImage::OnImageStreamingStarted

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 76 · function

```
void UCommonLazyImage::OnImageStreamingStarted(TSoftObjectPtr<UObject> SoftObject)
```

AST · строки 76–81

```
78 Вызывает Super::OnImageStreamingStarted(SoftObject)
80 Вызывает SetIsLoading(true)
```

<a id="sym-598937"></a>

## UCommonLazyImage::OnImageStreamingComplete

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 83 · function

```
void UCommonLazyImage::OnImageStreamingComplete(TSoftObjectPtr<UObject> LoadedSoftObject)
```

AST · строки 83–88

```
85 Вызывает Super::OnImageStreamingComplete(LoadedSoftObject)
87 Вызывает SetIsLoading(false)
```

<a id="sym-598938"></a>

## UCommonLazyImage::RebuildImageWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 90 · function

```
TSharedRef<SWidget> UCommonLazyImage::RebuildImageWidget()
```

Возвращает результат Super::RebuildWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–94

```
93 Возвращает Super::RebuildWidget()
```

<a id="sym-598939"></a>

## UCommonLazyImage::IsLoading

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 96 · function

```
bool UCommonLazyImage::IsLoading() const
```

AST · строки 96–99

```
98 Возвращает MyLoadGuard.IsValid() && MyLoadGuard->IsLoading()
```

<a id="sym-598940"></a>

## UCommonLazyImage::SetMaterialTextureParamName

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 101 · function

```
void UCommonLazyImage::SetMaterialTextureParamName(FName TextureParamName)
```

AST · строки 101–107

```
103 Если (Cast<UMaterialInterface>(GetBrush().GetResourceObject()) != nullptr)
105   Записывает в MaterialTextureParamName значение TextureParamName
```

<a id="sym-598941"></a>

## UCommonLazyImage::SetBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 109 · function

```
void UCommonLazyImage::SetBrush(const FSlateBrush & InBrush)
```

AST · строки 109–113

```
111 Вызывает Super::SetBrush(InBrush)
112 Записывает в MaterialTextureParamName значение NAME_None
```

<a id="sym-598942"></a>

## UCommonLazyImage::SetBrushFromAsset

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 115 · function

```
void UCommonLazyImage::SetBrushFromAsset(USlateBrushAsset * Asset)
```

AST · строки 115–119

```
117 Вызывает Super::SetBrushFromAsset(Asset)
118 Записывает в MaterialTextureParamName значение NAME_None
```

<a id="sym-598943"></a>

## UCommonLazyImage::SetBrushFromTexture

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 121 · function

```
void UCommonLazyImage::SetBrushFromTexture(UTexture2D * Texture,bool bMatchSize)
```

Передаёт управление SetBrushObjectInternal с аргументами Texture, bMatchSize. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает SetBrushObjectInternal(Texture, bMatchSize)
```

<a id="sym-598944"></a>

## UCommonLazyImage::SetBrushFromTextureDynamic

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 126 · function

```
void UCommonLazyImage::SetBrushFromTextureDynamic(UTexture2DDynamic * Texture,bool bMatchSize)
```

Передаёт управление SetBrushObjectInternal с аргументами Texture, bMatchSize. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает SetBrushObjectInternal(Texture, bMatchSize)
```

<a id="sym-598945"></a>

## UCommonLazyImage::SetBrushFromMaterial

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 131 · function

```
void UCommonLazyImage::SetBrushFromMaterial(UMaterialInterface * Material)
```

Передаёт управление SetBrushObjectInternal с аргументами Material. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает SetBrushObjectInternal(Material)
```

<a id="sym-598946"></a>

## UCommonLazyImage::SetBrushFromLazyTexture

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 136 · function

```
void UCommonLazyImage::SetBrushFromLazyTexture(const TSoftObjectPtr<UTexture2D> & LazyTexture,bool bMatchSize)
```

AST · строки 136–146

```
138 Если (!LazyTexture.IsNull())
140   Вызывает SetBrushFromSoftTexture(LazyTexture, bMatchSize)
142 Иначе
144   Вызывает ShowDefaultImage()
```

<a id="sym-598947"></a>

## UCommonLazyImage::SetBrushFromLazyMaterial

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 148 · function

```
void UCommonLazyImage::SetBrushFromLazyMaterial(const TSoftObjectPtr<UMaterialInterface> & LazyMaterial)
```

AST · строки 148–158

```
150 Если (!LazyMaterial.IsNull())
152   Вызывает SetBrushFromSoftMaterial(LazyMaterial)
154 Иначе
156   Вызывает ShowDefaultImage()
```

<a id="sym-598948"></a>

## UCommonLazyImage::SetBrushFromLazyDisplayAsset

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 160 · function

```
void UCommonLazyImage::SetBrushFromLazyDisplayAsset(const TSoftObjectPtr<UObject> & LazyObject,bool bMatchTextureSize)
```

AST · строки 160–191

```
162 Если (!LazyObject.IsNull())
164   Объявляет — TWeakObjectPtr<UCommonLazyImage> WeakThis(this);
166   Вызывает RequestAsyncLoad(LazyObject, [WeakThis, LazyObject, bMatchTextureSize]() { if (UImage* StrongThis = WeakThis.Get()) { ensureMsgf(LazyObject.Get(), TEXT("Failed to load %s"), *LazyObject.ToSoftObjectPath().ToString()); if (UTexture2D* AsTexture = Cast<UTexture2D>(LazyObject.Get())) { StrongThis->SetBrushFromTexture(AsTexture, bMatchTextureSize); } else if (TScriptInterface<ISlateTextureAtlasInterface> AsAtlasInterface = LazyObject.Get()) { StrongThis->SetBrushFromAtlasInterface(AsAtlasInterface, bMatchTextureSize); } else if (UMaterialInterface* AsMaterial = Cast<UMaterialInterface>(LazyObject.Get())) { StrongThis->SetBrushFromMaterial(AsMaterial); } } } )
187 Иначе
189   Вызывает ShowDefaultImage()
```

<a id="sym-598949"></a>

## UCommonLazyImage::SetBrushFromLazyDisplayAsset::__anonad02d35c0102

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 167 · function

```
UCommonLazyImage::SetBrushFromLazyDisplayAsset::__anonad02d35c0102()
```

Лямбда AST · строки 167–184

```
167 Захват лямбды — [WeakThis, LazyObject, bMatchTextureSize]
168 Если (UImage* StrongThis = WeakThis.Get())
170   Вызывает ensureMsgf(LazyObject.Get(), TEXT("Failed to load %s"), *LazyObject.ToSoftObjectPath().ToString())
171   Если (UTexture2D* AsTexture = Cast<UTexture2D>(LazyObject.Get()))
173     Вызывает StrongThis->SetBrushFromTexture(AsTexture, bMatchTextureSize)
175   Иначе
175     Если (TScriptInterface<ISlateTextureAtlasInterface> AsAtlasInterface = LazyObject.Get())
177       Вызывает StrongThis->SetBrushFromAtlasInterface(AsAtlasInterface, bMatchTextureSize)
179     Иначе
179       Если (UMaterialInterface* AsMaterial = Cast<UMaterialInterface>(LazyObject.Get()))
181         Вызывает StrongThis->SetBrushFromMaterial(AsMaterial)
```

<a id="sym-598950"></a>

## UCommonLazyImage::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 194 · function

```
const FText UCommonLazyImage::GetPaletteCategory()
```

AST · строки 194–197

```
196 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-598951"></a>

## UCommonLazyImage::CanEditChange

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 199 · function

```
bool UCommonLazyImage::CanEditChange(const FProperty * InProperty) const
```

AST · строки 199–207

```
201 Если (InProperty->GetFName().IsEqual(GET_MEMBER_NAME_CHECKED(UCommonLazyImage, MaterialTextureParamName)))
204   Возвращает Cast<UMaterialInterface>(GetBrush().GetResourceObject()) != nullptr
206 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-598952"></a>

## UCommonLazyImage::SetIsLoading

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 211 · function

```
void UCommonLazyImage::SetIsLoading(bool bIsLoading)
```

AST · строки 211–217

```
213 Если (MyLoadGuard.IsValid())
215   Вызывает MyLoadGuard->SetForceShowSpinner(bIsLoading)
```

<a id="sym-598953"></a>

## UCommonLazyImage::HandleLoadGuardStateChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 219 · function

```
void UCommonLazyImage::HandleLoadGuardStateChanged(bool bIsLoading)
```

AST · строки 219–223

```
221 Вызывает OnLoadingStateChangedEvent.Broadcast(bIsLoading)
222 Вызывает BP_OnLoadingStateChanged.Broadcast(bIsLoading)
```

<a id="sym-598954"></a>

## UCommonLazyImage::ShowDefaultImage

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 225 · function

```
void UCommonLazyImage::ShowDefaultImage()
```

AST · строки 225–236

```
227 Объявляет — UObject* DefaultBrushImage = ICommonUIModule::GetSettings().GetDefaultImageResourceObject();
228 Если (UMaterialInterface* AsMaterial = Cast<UMaterialInterface>(DefaultBrushImage))
230   Вызывает SetBrushObjectInternal(AsMaterial)
232 Иначе
234   Вызывает SetBrushObjectInternal(Cast<UTexture2D>(DefaultBrushImage))
```

<a id="sym-598955"></a>

## UCommonLazyImage::SetBrushObjectInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 238 · function

```
void UCommonLazyImage::SetBrushObjectInternal(UMaterialInterface * Material)
```

AST · строки 238–243

```
241 Записывает в MaterialTextureParamName значение NAME_None
242 Вызывает UImage::SetBrushFromMaterial(Material)
```

<a id="sym-598956"></a>

## UCommonLazyImage::SetBrushObjectInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 245 · function

```
void UCommonLazyImage::SetBrushObjectInternal(UTexture * Texture,bool bMatchSize)
```

AST · строки 245–287

```
247 Объявляет — bool bAppliedTextureToMaterial = false;
248 Если (!MaterialTextureParamName.IsNone())
250   Если (UMaterialInstanceDynamic* BrushMID = GetDynamicMaterial())
252     Записывает в bAppliedTextureToMaterial значение true
253     Вызывает BrushMID->SetTextureParameterValue(MaterialTextureParamName, Texture)
254     Если (bMatchSize)
256       Объявляет — FSlateBrush CurrentBrush = GetBrush();
257       Если (UTexture2DDynamic* AsDynamicTexture = Cast<UTexture2DDynamic>(Texture))
259         Записывает в CurrentBrush.ImageSize.X значение AsDynamicTexture->SizeX
260         Записывает в CurrentBrush.ImageSize.Y значение AsDynamicTexture->SizeY
262       Иначе
262         Если (UTexture2D* AsTexture2D = Cast<UTexture2D>(Texture))
264           Ветка препроцессора — #if WITH_EDITOR
265             Вызывает FTextureCompilingManager::Get().FinishCompilation({ Texture })
267           Записывает в CurrentBrush.ImageSize.X значение AsTexture2D->GetSizeX()
268           Записывает в CurrentBrush.ImageSize.Y значение AsTexture2D->GetSizeY()
270       Вызывает Super::SetBrush(CurrentBrush)
276 Если (!bAppliedTextureToMaterial)
278   Если (UTexture2DDynamic* AsDynamicTexture = Cast<UTexture2DDynamic>(Texture))
280     Вызывает UImage::SetBrushFromTextureDynamic(AsDynamicTexture)
282   Иначе
284     Вызывает UImage::SetBrushFromTexture(Cast<UTexture2D>(Texture), bMatchSize)
```

<a id="sym-598957"></a>

## UCommonLazyImage::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyImage.cpp, строка 289 · function

```
void UCommonLazyImage::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 289–294

```
291 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
293 Вызывает MyLoadGuard.Reset()
```

<a id="sym-598958"></a>

## UCommonLazyWidget::UCommonLazyWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 11 · function

```
UCommonLazyWidget::UCommonLazyWidget(const FObjectInitializer & Initializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(Initializer)
14 Записывает в LoadingBackgroundBrush.DrawAs значение ESlateBrushDrawType::NoDrawType
15 Записывает в LoadingThrobberBrush.DrawAs значение ESlateBrushDrawType::NoDrawType
16 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-598959"></a>

## UCommonLazyWidget::SetLazyContent

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 19 · function

```
void UCommonLazyWidget::SetLazyContent(const TSoftClassPtr<UUserWidget> SoftWidget)
```

Передаёт управление SetLazyContentInternal с аргументами SoftWidget, {}. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает SetLazyContentInternal(SoftWidget, {})
```

<a id="sym-598960"></a>

## UCommonLazyWidget::SetLazyContentWithCallback

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 24 · function

```
void UCommonLazyWidget::SetLazyContentWithCallback(const TSoftClassPtr<UUserWidget> SoftWidget,const FOnWidgetCreated & OnCreatedCallback)
```

AST · строки 24–27

```
26 Вызывает SetLazyContentInternal<UUserWidget>(SoftWidget, [OnCreatedCallback](UUserWidget& Widget) { OnCreatedCallback.ExecuteIfBound(&Widget); })
```

<a id="sym-598961"></a>

## UCommonLazyWidget::SetLazyContentWithCallback::__anon7d9a559d0102

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 26 · function

```
UCommonLazyWidget::SetLazyContentWithCallback::__anon7d9a559d0102(UUserWidget& Widget)
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — [OnCreatedCallback]
26 Вызывает OnCreatedCallback.ExecuteIfBound(&Widget)
```

<a id="sym-598962"></a>

## UCommonLazyWidget::LoadLazyContent

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 29 · function

```
void UCommonLazyWidget::LoadLazyContent()
```

Передаёт управление LoadLazyContent с аргументами {}. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает LoadLazyContent({})
```

<a id="sym-598963"></a>

## UCommonLazyWidget::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 34 · function

```
TSharedRef<SWidget> UCommonLazyWidget::RebuildWidget()
```

AST · строки 34–45

```
36 Записывает в MyLoadGuard значение SNew(SLoadGuard) .Throbber(LoadingThrobberBrush.DrawAs != ESlateBrushDrawType::NoDrawType ? SNew(SImage).Image(&LoadingThrobberBrush) : TSharedPtr<SWidget>(nullptr)) .GuardBackgroundBrush(&LoadingBackgroundBrush) .OnLoadingStateChanged_UObject(this, &ThisClass::HandleLoadGuardStateChanged) [ Content ? Content->TakeWidget() : SNullWidget::NullWidget ]
44 Возвращает MyLoadGuard.ToSharedRef()
```

<a id="sym-598964"></a>

## UCommonLazyWidget::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 47 · function

```
void UCommonLazyWidget::OnWidgetRebuilt()
```

AST · строки 47–55

```
49 Вызывает Super::OnWidgetRebuilt()
51 Если (StreamingHandle.IsValid() && StreamingHandle->IsLoadingInProgress())
53   Вызывает MyLoadGuard->SetForceShowSpinner(true)
```

<a id="sym-598965"></a>

## UCommonLazyWidget::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 57 · function

```
void UCommonLazyWidget::SynchronizeProperties()
```

AST · строки 57–79

```
59 Вызывает Super::SynchronizeProperties()
61 Если (MyLoadGuard.IsValid())
63   Вызывает MyLoadGuard->SetThrobber(LoadingThrobberBrush.DrawAs != ESlateBrushDrawType::NoDrawType ? SNew(SImage).Image(&LoadingThrobberBrush) : TSharedPtr<SWidget>(nullptr))
65   Ветка препроцессора — #if WITH_EDITOR
66     Если (IsDesignTime())
68       Если (!WidgetClass.IsNull())
70         Вызывает SetLazyContent(WidgetClass)
72       Иначе
74         Вызывает MyLoadGuard->SetForceShowSpinner(true)
```

<a id="sym-598966"></a>

## UCommonLazyWidget::SetForceShowSpinner

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 81 · function

```
void UCommonLazyWidget::SetForceShowSpinner(bool bShowLoading)
```

AST · строки 81–87

```
83 Если (MyLoadGuard.IsValid())
85   Вызывает MyLoadGuard->SetForceShowSpinner(bShowLoading)
```

<a id="sym-598967"></a>

## UCommonLazyWidget::CancelStreaming

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 89 · function

```
void UCommonLazyWidget::CancelStreaming()
```

AST · строки 89–101

```
91 Если (StreamingHandle.IsValid())
93   Вызывает StreamingHandle->CancelHandle()
94   Вызывает StreamingHandle.Reset()
97 Если (MyLoadGuard.IsValid())
99   Вызывает MyLoadGuard->SetForceShowSpinner(false)
```

<a id="sym-598968"></a>

## UCommonLazyWidget::OnStreamingStarted

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 103 · function

```
void UCommonLazyWidget::OnStreamingStarted(TSoftClassPtr<UObject> SoftObject)
```

AST · строки 103–109

```
105 Если (MyLoadGuard.IsValid())
107   Вызывает MyLoadGuard->SetForceShowSpinner(true)
```

<a id="sym-598969"></a>

## UCommonLazyWidget::OnStreamingComplete

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 111 · function

```
void UCommonLazyWidget::OnStreamingComplete(TSoftClassPtr<UObject> LoadedSoftObject)
```

AST · строки 111–117

```
113 Если (MyLoadGuard.IsValid())
115   Вызывает MyLoadGuard->SetForceShowSpinner(false)
```

<a id="sym-598970"></a>

## UCommonLazyWidget::IsLoading

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 119 · function

```
bool UCommonLazyWidget::IsLoading() const
```

AST · строки 119–122

```
121 Возвращает MyLoadGuard.IsValid() && MyLoadGuard->IsLoading()
```

<a id="sym-598971"></a>

## UCommonLazyWidget::SetLoadedContent

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 124 · function

```
void UCommonLazyWidget::SetLoadedContent(UUserWidget * InContent)
```

AST · строки 124–152

```
126 Объявляет — const bool bPerformActivateDeactivate = !IsDesignTime();
128 Если (bPerformActivateDeactivate)
130   Если (UCommonActivatableWidget* OutgoingActivatable = Cast<UCommonActivatableWidget>(Content))
132     Вызывает OutgoingActivatable->DeactivateWidget()
136 Записывает в Content значение InContent
138 Если (MyLoadGuard.IsValid())
140   Вызывает MyLoadGuard->SetContent(InContent ? InContent->TakeWidget() : SNullWidget::NullWidget)
143 Если (bPerformActivateDeactivate)
145   Если (UCommonActivatableWidget* IncomingActivatable = Cast<UCommonActivatableWidget>(Content))
147     Вызывает IncomingActivatable->ActivateWidget()
151 Вызывает OnContentChangedEvent.Broadcast(Content)
```

<a id="sym-598972"></a>

## UCommonLazyWidget::RequestAsyncLoad

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 154 · function

```
void UCommonLazyWidget::RequestAsyncLoad(TSoftClassPtr<UObject> SoftObject,TFunction<void ()> && Callback)
```

AST · строки 154–157

```
156 Вызывает RequestAsyncLoad(SoftObject, FStreamableDelegate::CreateLambda(MoveTemp(Callback)))
```

<a id="sym-598973"></a>

## UCommonLazyWidget::RequestAsyncLoad

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 159 · function

```
void UCommonLazyWidget::RequestAsyncLoad(TSoftClassPtr<UObject> SoftObject,FStreamableDelegate DelegateToCall)
```

AST · строки 159–193

```
161 Вызывает CancelStreaming()
163 Если (UObject* StrongObject = SoftObject.Get())
165   Вызывает DelegateToCall.ExecuteIfBound()
166   Завершает вызов без значения
169 Вызывает OnStreamingStarted(SoftObject)
171 Объявляет — TWeakObjectPtr<UCommonLazyWidget> WeakThis(this);
172 Записывает в StreamingObjectPath значение SoftObject.ToSoftObjectPath()
173 Записывает в StreamingHandle значение UAssetManager::GetStreamableManager().RequestAsyncLoad( StreamingObjectPath, [WeakThis, DelegateToCall, SoftObject]() { if (ThisClass* StrongThis = WeakThis.Get()) { // If the object paths don't match, then this delegate was interrupted, but had already been queued for a callback // so ignore everything and abort. if (StrongThis->StreamingObjectPath != SoftObject.ToSoftObjectPath()) { return; // Abort! } // Call the delegate to do whatever is needed, probably set the new image. DelegateToCall.ExecuteIfBound(); // Note that the streaming has completed. StrongThis->OnStreamingComplete(SoftObject); } }, FStreamableManager::AsyncLoadHighPriority)
```

<a id="sym-598974"></a>

## UCommonLazyWidget::RequestAsyncLoad::__anon7d9a559d0202

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 175 · function

```
UCommonLazyWidget::RequestAsyncLoad::__anon7d9a559d0202()
```

Лямбда AST · строки 175–191

```
175 Захват лямбды — [WeakThis, DelegateToCall, SoftObject]
176 Если (ThisClass* StrongThis = WeakThis.Get())
180   Если (StrongThis->StreamingObjectPath != SoftObject.ToSoftObjectPath())
182     Завершает вызов без значения
186   Вызывает DelegateToCall.ExecuteIfBound()
189   Вызывает StrongThis->OnStreamingComplete(SoftObject)
```

<a id="sym-598975"></a>

## UCommonLazyWidget::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 196 · function

```
const FText UCommonLazyWidget::GetPaletteCategory()
```

AST · строки 196–199

```
198 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-598976"></a>

## UCommonLazyWidget::HandleLoadGuardStateChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 202 · function

```
void UCommonLazyWidget::HandleLoadGuardStateChanged(bool bIsLoading)
```

AST · строки 202–206

```
204 Вызывает OnLoadingStateChangedEvent.Broadcast(bIsLoading)
205 Вызывает BP_OnLoadingStateChanged.Broadcast(bIsLoading)
```

<a id="sym-598977"></a>

## UCommonLazyWidget::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLazyWidget.cpp, строка 208 · function

```
void UCommonLazyWidget::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 208–213

```
210 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
212 Вызывает MyLoadGuard.Reset()
```

<a id="sym-598978"></a>

## UCommonListView::UCommonListView

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonListView.cpp, строка 13 · function

```
UCommonListView::UCommonListView(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjectInitializer)
16 Вызывает SetVisibilityInternal(ESlateVisibility::Visible)
17 Записывает в bEnableScrollAnimation значение true
```

<a id="sym-598979"></a>

## UCommonListView::SetEntrySpacing

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonListView.cpp, строка 20 · function

```
void UCommonListView::SetEntrySpacing(float InEntrySpacing)
```

AST · строки 20–24

```
22 Вызывает SetHorizontalEntrySpacing(InEntrySpacing)
23 Вызывает SetVerticalEntrySpacing(InEntrySpacing)
```

<a id="sym-598980"></a>

## UCommonListView::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonListView.cpp, строка 27 · function

```
const FText UCommonListView::GetPaletteCategory()
```

AST · строки 27–30

```
29 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-598981"></a>

## UCommonListView::RebuildListWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonListView.cpp, строка 33 · function

```
TSharedRef<STableViewBase> UCommonListView::RebuildListWidget()
```

AST · строки 33–36

```
35 Возвращает ConstructListView<SCommonListView>()
```

<a id="sym-598982"></a>

## UCommonListView::OnGenerateEntryWidgetInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonListView.cpp, строка 38 · function

```
UUserWidget & UCommonListView::OnGenerateEntryWidgetInternal(UObject * Item,TSubclassOf<UUserWidget> DesiredEntryClass,const TSharedRef<STableViewBase> & OwnerTable)
```

Границы Ctags · строки 38–45

```
40 Если (DesiredEntryClass->IsChildOf<UCommonButtonBase>())
42   Возвращает GenerateTypedEntry<UUserWidget, SCommonButtonTableRow<UObject*>>(DesiredEntryClass, OwnerTable)
44 Возвращает GenerateTypedEntry(DesiredEntryClass, OwnerTable)
```

<a id="sym-598983"></a>

## SLoadGuard::SLoadGuard

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 24 · function

```
SLoadGuard::SLoadGuard()
```

Передаёт управление SetCanTick с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает SetCanTick(false)
```

<a id="sym-598984"></a>

## SLoadGuard::Construct

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 29 · function

```
void SLoadGuard::Construct(const FArguments & InArgs)
```

AST · строки 29–109

```
31 Объявляет — FTextBlockStyle TextBlockStyle;
32 Объявляет — const bool bTextStyleSet = (InArgs._GuardTextStyle != nullptr);
33 Если (bTextStyleSet)
35   Объявляет — TSubclassOf<UCommonTextStyle> SourceStyle = InArgs._GuardTextStyle;
36   Если (const UCommonTextStyle* StyleCDO = GetDefault<UCommonTextStyle>(SourceStyle))
38     Вызывает StyleCDO->ToTextBlockStyle(TextBlockStyle)
42 Записывает в OnLoadingStateChanged значение InArgs._OnLoadingStateChanged
44 Объявляет — TSharedRef<SWidget> Throbber = InArgs._Throbber.IsValid() ? InArgs._Throbber.ToSharedRef() : SNew(SImage).Image(&ICommonUIModule::GetSettings().GetDefaultThrobberBrush());
46 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(ContentBorder, SBorder) .Padding(0.f) .BorderImage(nullptr) .Visibility(EVisibility::SelfHitTestInvisible) [ InArgs._Content.Widget ] ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(GuardBorder, SBorder) .Visibility(EVisibility::Collapsed) .HAlign(InArgs._ThrobberHAlign) .VAlign(VAlign_Center) .BorderImage(InArgs._GuardBackgroundBrush) .Padding(0.f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .StretchDirection(EStretchDirection::DownOnly) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Expose(ThrobberSlot) .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.f, 0.f, InArgs._GuardText.IsEmpty() ? 0.f : 18.f, 0.f) [ Throbber ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew(GuardTextBlock, STextBlock) .Text(InArgs._GuardText) ] ] ] ] ]
103 Если (bTextStyleSet)
105   Вызывает GuardTextBlock->SetTextStyle(&TextBlockStyle)
108 Вызывает SetForceShowSpinner(false)
```

<a id="sym-598985"></a>

## SLoadGuard::ComputeDesiredSize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 111 · function

```
FVector2D SLoadGuard::ComputeDesiredSize(float) const
```

Возвращает результат ContentBorder->GetDesiredSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–115

```
114 Возвращает ContentBorder->GetDesiredSize()
```

<a id="sym-598986"></a>

## SLoadGuard::SetForceShowSpinner

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 117 · function

```
void SLoadGuard::SetForceShowSpinner(bool bInForceShowSpinner)
```

AST · строки 117–121

```
119 Записывает в bForceShowSpinner значение bInForceShowSpinner
120 Вызывает UpdateLoadingAppearance()
```

<a id="sym-598987"></a>

## SLoadGuard::SetContent

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 123 · function

```
void SLoadGuard::SetContent(const TSharedRef<SWidget> & InContent)
```

Передаёт управление ContentBorder->SetContent с аргументами InContent. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает ContentBorder->SetContent(InContent)
```

<a id="sym-598988"></a>

## SLoadGuard::SetThrobberHAlign

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 128 · function

```
void SLoadGuard::SetThrobberHAlign(EHorizontalAlignment InHAlign)
```

Передаёт управление GuardBorder->SetHAlign с аргументами InHAlign. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает GuardBorder->SetHAlign(InHAlign)
```

<a id="sym-598989"></a>

## SLoadGuard::SetThrobber

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 133 · function

```
void SLoadGuard::SetThrobber(const TSharedPtr<SWidget> & InThrobber)
```

AST · строки 133–139

```
135 Если (ThrobberSlot)
137   Вызывает ThrobberSlot->AttachWidget(InThrobber.IsValid() ? InThrobber.ToSharedRef() : SNew(SImage).Image(&ICommonUIModule::GetSettings().GetDefaultThrobberBrush()))
```

<a id="sym-598990"></a>

## SLoadGuard::SetGuardText

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 141 · function

```
void SLoadGuard::SetGuardText(const FText & InText)
```

Передаёт управление GuardTextBlock->SetText с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает GuardTextBlock->SetText(InText)
```

<a id="sym-598991"></a>

## SLoadGuard::SetGuardTextStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 146 · function

```
void SLoadGuard::SetGuardTextStyle(const FTextBlockStyle & InGuardTextStyle)
```

Передаёт управление GuardTextBlock->SetTextStyle с аргументами &InGuardTextStyle. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает GuardTextBlock->SetTextStyle(&InGuardTextStyle)
```

<a id="sym-598992"></a>

## SLoadGuard::SetGuardBackgroundBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 151 · function

```
void SLoadGuard::SetGuardBackgroundBrush(const FSlateBrush * InGuardBackground)
```

Передаёт управление GuardBorder->SetBorderImage с аргументами InGuardBackground. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает GuardBorder->SetBorderImage(InGuardBackground)
```

<a id="sym-598993"></a>

## SLoadGuard::UpdateLoadingAppearance

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 156 · function

```
void SLoadGuard::UpdateLoadingAppearance()
```

AST · строки 156–176

```
158 Если (bIsShowingSpinner && !StreamingHandle.IsValid() && !bForceShowSpinner)
161   Записывает в bIsShowingSpinner значение false
162   Вызывает OnLoadingStateChanged.ExecuteIfBound(false)
163   Вызывает ContentBorder->SetVisibility(EVisibility::SelfHitTestInvisible)
164   Вызывает GuardBorder->SetVisibility(EVisibility::Collapsed)
165   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
167 Иначе
167   Если (!bIsShowingSpinner && (StreamingHandle.IsValid() || bForceShowSpinner))
170     Записывает в bIsShowingSpinner значение true
171     Вызывает OnLoadingStateChanged.ExecuteIfBound(true)
172     Вызывает ContentBorder->SetVisibility(EVisibility::Collapsed)
173     Вызывает GuardBorder->SetVisibility(EVisibility::SelfHitTestInvisible)
174     Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-598994"></a>

## SLoadGuard::GuardAndLoadAsset

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 178 · function

```
void SLoadGuard::GuardAndLoadAsset(const TSoftObjectPtr<UObject> & InLazyAsset,FOnLoadGuardAssetLoaded OnAssetLoaded)
```

AST · строки 178–217

```
180 Объявляет — const bool bIsChangingAsset = LazyAsset != InLazyAsset;
183 Если (bIsChangingAsset)
185   Если (StreamingHandle.IsValid())
187     Вызывает StreamingHandle->CancelHandle()
188     Вызывает StreamingHandle.Reset()
192 Записывает в LazyAsset значение InLazyAsset
195 Если (InLazyAsset.IsValid())
197   Вызывает OnAssetLoaded.ExecuteIfBound(InLazyAsset.Get())
200 Иначе
200   Если (bIsChangingAsset && !InLazyAsset.IsNull())
202     Объявляет — TWeakPtr<SLoadGuard> LocalWeakThis = SharedThis(this);
203     Записывает в StreamingHandle значение UAssetManager::GetStreamableManager().RequestAsyncLoad(InLazyAsset.ToSoftObjectPath(), [this, LocalWeakThis, OnAssetLoaded]() { if (LocalWeakThis.IsValid() && LazyAsset.IsValid()) { StreamingHandle.Reset(); UpdateLoadingAppearance(); OnAssetLoaded.ExecuteIfBound(LazyAsset.Get()); } }, FStreamableManager::AsyncLoadHighPriority)
216 Вызывает UpdateLoadingAppearance()
```

<a id="sym-598995"></a>

## SLoadGuard::GuardAndLoadAsset::__anon9212bf0c0102

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 205 · function

```
SLoadGuard::GuardAndLoadAsset::__anon9212bf0c0102()
```

Лямбда AST · строки 205–213

```
204 Захват лямбды — [this, LocalWeakThis, OnAssetLoaded]
206 Если (LocalWeakThis.IsValid() && LazyAsset.IsValid())
208   Вызывает StreamingHandle.Reset()
209   Вызывает UpdateLoadingAppearance()
211   Вызывает OnAssetLoaded.ExecuteIfBound(LazyAsset.Get())
```

<a id="sym-598996"></a>

## ULoadGuardSlot::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 223 · function

```
void ULoadGuardSlot::SynchronizeProperties()
```

AST · строки 223–234

```
225 Вызывает Super::SynchronizeProperties()
227 Если (LoadGuard.IsValid())
229   Объявляет — TSharedRef<SBorder> ContentBorder = LoadGuard.Pin()->GetContentBorder();
230   Вызывает ContentBorder->SetPadding(Padding)
231   Вызывает ContentBorder->SetHAlign(HorizontalAlignment)
232   Вызывает ContentBorder->SetVAlign(VerticalAlignment)
```

<a id="sym-598997"></a>

## ULoadGuardSlot::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 236 · function

```
void ULoadGuardSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 236–240

```
238 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
239 Вызывает LoadGuard.Reset()
```

<a id="sym-598998"></a>

## ULoadGuardSlot::BuildSlot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 242 · function

```
void ULoadGuardSlot::BuildSlot(TSharedRef<SLoadGuard> InLoadGuard)
```

AST · строки 242–252

```
244 Записывает в LoadGuard значение InLoadGuard
246 Объявляет — TSharedRef<SBorder> ContentBorder = InLoadGuard->GetContentBorder();
247 Вызывает ContentBorder->SetPadding(Padding)
248 Вызывает ContentBorder->SetHAlign(HorizontalAlignment)
249 Вызывает ContentBorder->SetVAlign(VerticalAlignment)
251 Вызывает ContentBorder->SetContent(Content ? Content->TakeWidget() : SNullWidget::NullWidget)
```

<a id="sym-598999"></a>

## ULoadGuardSlot::SetPadding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 254 · function

```
void ULoadGuardSlot::SetPadding(FMargin InPadding)
```

AST · строки 254–261

```
256 Записывает в Padding значение InPadding
257 Если (LoadGuard.IsValid())
259   Вызывает LoadGuard.Pin()->GetContentBorder()->SetPadding(InPadding)
```

<a id="sym-599000"></a>

## ULoadGuardSlot::SetHorizontalAlignment

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 263 · function

```
void ULoadGuardSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 263–270

```
265 Записывает в HorizontalAlignment значение InHorizontalAlignment
266 Если (LoadGuard.IsValid())
268   Вызывает LoadGuard.Pin()->GetContentBorder()->SetHAlign(InHorizontalAlignment)
```

