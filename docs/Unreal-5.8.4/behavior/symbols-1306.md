# Записи 1305001–1306000

[По модулям](README.md) · [Предыдущий том](symbols-1305.md) · [Следующий том](symbols-1307.md)

<a id="sym-1305001"></a>

## UKismetMathLibrary::GreaterEqual_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3285 · prototype

```
UE_INL_API bool UKismetMathLibrary::GreaterEqual_DateTimeDateTime(FDateTime A,FDateTime B)
```

Комментарий исходника

```
Returns true if A is greater than or equal to B (A >= B)
```

<a id="sym-1305002"></a>

## UKismetMathLibrary::Less_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3289 · prototype

```
UE_INL_API bool UKismetMathLibrary::Less_DateTimeDateTime(FDateTime A,FDateTime B)
```

Комментарий исходника

```
Returns true if A is less than B (A < B)
```

<a id="sym-1305003"></a>

## UKismetMathLibrary::LessEqual_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3293 · prototype

```
UE_INL_API bool UKismetMathLibrary::LessEqual_DateTimeDateTime(FDateTime A,FDateTime B)
```

Комментарий исходника

```
Returns true if A is less than or equal to B (A <= B)
```

<a id="sym-1305004"></a>

## UKismetMathLibrary::GetDate

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3297 · prototype

```
UE_INL_API FDateTime UKismetMathLibrary::GetDate(FDateTime A)
```

Комментарий исходника

```
Returns the date component of A
```

<a id="sym-1305005"></a>

## UKismetMathLibrary::GetDay

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3301 · prototype

```
UE_INL_API int32 UKismetMathLibrary::GetDay(FDateTime A)
```

Комментарий исходника

```
Returns the day component of A (1 to 31)
```

<a id="sym-1305006"></a>

## UKismetMathLibrary::GetDayOfYear

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3305 · prototype

```
UE_INL_API int32 UKismetMathLibrary::GetDayOfYear(FDateTime A)
```

Комментарий исходника

```
Returns the day of year of A
```

<a id="sym-1305007"></a>

## UKismetMathLibrary::GetHour

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3309 · prototype

```
UE_INL_API int32 UKismetMathLibrary::GetHour(FDateTime A)
```

Комментарий исходника

```
Returns the hour component of A (24h format)
```

<a id="sym-1305008"></a>

## UKismetMathLibrary::GetHour12

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3313 · prototype

```
UE_INL_API int32 UKismetMathLibrary::GetHour12(FDateTime A)
```

Комментарий исходника

```
Returns the hour component of A (12h format)
```

<a id="sym-1305009"></a>

## UKismetMathLibrary::GetMillisecond

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3317 · prototype

```
UE_INL_API int32 UKismetMathLibrary::GetMillisecond(FDateTime A)
```

Комментарий исходника

```
Returns the millisecond component of A
```

<a id="sym-1305010"></a>

## UKismetMathLibrary::GetMinute

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3321 · prototype

```
UE_INL_API int32 UKismetMathLibrary::GetMinute(FDateTime A)
```

Комментарий исходника

```
Returns the minute component of A
```

<a id="sym-1305011"></a>

## UKismetMathLibrary::GetMonth

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3325 · prototype

```
UE_INL_API int32 UKismetMathLibrary::GetMonth(FDateTime A)
```

Комментарий исходника

```
Returns the month component of A
```

<a id="sym-1305012"></a>

## UKismetMathLibrary::GetSecond

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3329 · prototype

```
UE_INL_API int32 UKismetMathLibrary::GetSecond(FDateTime A)
```

Комментарий исходника

```
Returns the second component of A
```

<a id="sym-1305013"></a>

## UKismetMathLibrary::GetTimeOfDay

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3333 · prototype

```
UE_INL_API FTimespan UKismetMathLibrary::GetTimeOfDay(FDateTime A)
```

Комментарий исходника

```
Returns the time elapsed since midnight of A
```

<a id="sym-1305014"></a>

## UKismetMathLibrary::GetYear

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3337 · prototype

```
UE_INL_API int32 UKismetMathLibrary::GetYear(FDateTime A)
```

Комментарий исходника

```
Returns the year component of A
```

<a id="sym-1305015"></a>

## UKismetMathLibrary::IsAfternoon

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3341 · prototype

```
UE_INL_API bool UKismetMathLibrary::IsAfternoon(FDateTime A)
```

Комментарий исходника

```
Returns whether A's time is in the afternoon
```

<a id="sym-1305016"></a>

## UKismetMathLibrary::IsMorning

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3345 · prototype

```
UE_INL_API bool UKismetMathLibrary::IsMorning(FDateTime A)
```

Комментарий исходника

```
Returns whether A's time is in the morning
```

<a id="sym-1305017"></a>

## UKismetMathLibrary::DaysInMonth

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3349 · prototype

```
UE_INL_API int32 UKismetMathLibrary::DaysInMonth(int32 Year,int32 Month)
```

Комментарий исходника

```
Returns the number of days in the given year and month
```

<a id="sym-1305018"></a>

## UKismetMathLibrary::DaysInYear

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3353 · prototype

```
UE_INL_API int32 UKismetMathLibrary::DaysInYear(int32 Year)
```

Комментарий исходника

```
Returns the number of days in the given year
```

<a id="sym-1305019"></a>

## UKismetMathLibrary::IsLeapYear

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3357 · prototype

```
UE_INL_API bool UKismetMathLibrary::IsLeapYear(int32 Year)
```

Комментарий исходника

```
Returns whether given year is a leap year
```

<a id="sym-1305020"></a>

## UKismetMathLibrary::DateTimeMaxValue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3361 · prototype

```
UE_INL_API FDateTime UKismetMathLibrary::DateTimeMaxValue()
```

Комментарий исходника

```
Returns the maximum date and time value
```

<a id="sym-1305021"></a>

## UKismetMathLibrary::DateTimeMinValue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3365 · prototype

```
UE_INL_API FDateTime UKismetMathLibrary::DateTimeMinValue()
```

Комментарий исходника

```
Returns the minimum date and time value
```

<a id="sym-1305022"></a>

## UKismetMathLibrary::Now

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3369 · prototype

```
UE_INL_API FDateTime UKismetMathLibrary::Now()
```

Комментарий исходника

```
Returns the local date and time on this computer
```

<a id="sym-1305023"></a>

## UKismetMathLibrary::Today

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3373 · prototype

```
UE_INL_API FDateTime UKismetMathLibrary::Today()
```

Комментарий исходника

```
Returns the local date on this computer
```

<a id="sym-1305024"></a>

## UKismetMathLibrary::UtcNow

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3377 · prototype

```
UE_INL_API FDateTime UKismetMathLibrary::UtcNow()
```

Комментарий исходника

```
Returns the UTC date and time on this computer
```

<a id="sym-1305025"></a>

## UKismetMathLibrary::DateTimeFromIsoString

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3381 · prototype

```
UE_INL_API bool UKismetMathLibrary::DateTimeFromIsoString(FString IsoString,FDateTime & Result)
```

Комментарий исходника

```
Converts a date string in ISO-8601 format to a DateTime object
```

<a id="sym-1305026"></a>

## UKismetMathLibrary::DateTimeFromString

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3385 · prototype

```
UE_INL_API bool UKismetMathLibrary::DateTimeFromString(FString DateTimeString,FDateTime & Result)
```

Комментарий исходника

```
Converts a date string to a DateTime object
```

<a id="sym-1305027"></a>

## UKismetMathLibrary::ToUnixTimestamp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3394 · prototype

```
UE_INL_API int64 UKismetMathLibrary::ToUnixTimestamp(const FDateTime & Time)
```

Комментарий исходника

```
Returns this date as the number of seconds since the Unix Epoch (January 1st of 1970).

@return Time of day.
@see FromUnixTimestamp
```

<a id="sym-1305028"></a>

## UKismetMathLibrary::ToUnixTimestampDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3403 · prototype

```
UE_INL_API double UKismetMathLibrary::ToUnixTimestampDouble(const FDateTime & Time)
```

Комментарий исходника

```
Returns this date as the number of seconds since the Unix Epoch (January 1st of 1970).

@return Time of day.
@see FromUnixTimestamp
```

<a id="sym-1305029"></a>

## UKismetMathLibrary::FromUnixTimestamp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3413 · prototype

```
UE_INL_API FDateTime UKismetMathLibrary::FromUnixTimestamp(const int64 UnixTime)
```

Комментарий исходника

```
Returns the date from Unix time (seconds from midnight 1970-01-01)

@param UnixTime Unix time (seconds from midnight 1970-01-01)
@return Gregorian date and time.
@see ToUnixTimestamp
```

<a id="sym-1305030"></a>

## UKismetMathLibrary::TimespanMaxValue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3421 · prototype

```
UE_INL_API FTimespan UKismetMathLibrary::TimespanMaxValue()
```

Комментарий исходника

```
Returns the maximum time span value
```

<a id="sym-1305031"></a>

## UKismetMathLibrary::TimespanMinValue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3425 · prototype

```
UE_INL_API FTimespan UKismetMathLibrary::TimespanMinValue()
```

Комментарий исходника

```
Returns the minimum time span value
```

<a id="sym-1305032"></a>

## UKismetMathLibrary::TimespanZeroValue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3429 · prototype

```
UE_INL_API FTimespan UKismetMathLibrary::TimespanZeroValue()
```

Комментарий исходника

```
Returns a zero time span value
```

<a id="sym-1305033"></a>

## UKismetMathLibrary::MakeTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3437 · prototype

```
FTimespan UKismetMathLibrary::MakeTimespan(int32 Days,int32 Hours,int32 Minutes,int32 Seconds,int32 Milliseconds)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330382)

Комментарий исходника

```
Makes a Timespan struct
```

<a id="sym-1305034"></a>

## UKismetMathLibrary::MakeTimespan2

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3441 · prototype

```
FTimespan UKismetMathLibrary::MakeTimespan2(int32 Days,int32 Hours,int32 Minutes,int32 Seconds,int32 FractionNano)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330383)

Комментарий исходника

```
Makes a Timespan struct
```

<a id="sym-1305035"></a>

## UKismetMathLibrary::BreakTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3445 · prototype

```
void UKismetMathLibrary::BreakTimespan(FTimespan InTimespan,int32 & Days,int32 & Hours,int32 & Minutes,int32 & Seconds,int32 & Milliseconds)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330384)

Комментарий исходника

```
Breaks a Timespan into its components
```

<a id="sym-1305036"></a>

## UKismetMathLibrary::BreakTimespan2

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3449 · prototype

```
void UKismetMathLibrary::BreakTimespan2(FTimespan InTimespan,int32 & Days,int32 & Hours,int32 & Minutes,int32 & Seconds,int32 & FractionNano)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330385)

Комментарий исходника

```
Breaks a Timespan into its components
```

<a id="sym-1305037"></a>

## UKismetMathLibrary::Add_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3453 · prototype

```
UE_INL_API FTimespan UKismetMathLibrary::Add_TimespanTimespan(FTimespan A,FTimespan B)
```

Комментарий исходника

```
Addition (A + B)
```

<a id="sym-1305038"></a>

## UKismetMathLibrary::Subtract_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3457 · prototype

```
UE_INL_API FTimespan UKismetMathLibrary::Subtract_TimespanTimespan(FTimespan A,FTimespan B)
```

Комментарий исходника

```
Subtraction (A - B)
```

<a id="sym-1305039"></a>

## UKismetMathLibrary::Multiply_TimespanFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3461 · prototype

```
UE_INL_API FTimespan UKismetMathLibrary::Multiply_TimespanFloat(FTimespan A,float Scalar)
```

Комментарий исходника

```
Scalar multiplication (A * s)
```

<a id="sym-1305040"></a>

## UKismetMathLibrary::Divide_TimespanFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3465 · prototype

```
UE_INL_API FTimespan UKismetMathLibrary::Divide_TimespanFloat(FTimespan A,float Scalar)
```

Комментарий исходника

```
Scalar division (A / s)
```

<a id="sym-1305041"></a>

## UKismetMathLibrary::EqualEqual_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3469 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_TimespanTimespan(FTimespan A,FTimespan B)
```

Комментарий исходника

```
Returns true if the values are equal (A == B)
```

<a id="sym-1305042"></a>

## UKismetMathLibrary::NotEqual_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3473 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_TimespanTimespan(FTimespan A,FTimespan B)
```

Комментарий исходника

```
Returns true if the values are not equal (A != B)
```

<a id="sym-1305043"></a>

## UKismetMathLibrary::Greater_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3477 · prototype

```
UE_INL_API bool UKismetMathLibrary::Greater_TimespanTimespan(FTimespan A,FTimespan B)
```

Комментарий исходника

```
Returns true if A is greater than B (A > B)
```

<a id="sym-1305044"></a>

## UKismetMathLibrary::GreaterEqual_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3481 · prototype

```
UE_INL_API bool UKismetMathLibrary::GreaterEqual_TimespanTimespan(FTimespan A,FTimespan B)
```

Комментарий исходника

```
Returns true if A is greater than or equal to B (A >= B)
```

<a id="sym-1305045"></a>

## UKismetMathLibrary::Less_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3485 · prototype

```
UE_INL_API bool UKismetMathLibrary::Less_TimespanTimespan(FTimespan A,FTimespan B)
```

Комментарий исходника

```
Returns true if A is less than B (A < B)
```

<a id="sym-1305046"></a>

## UKismetMathLibrary::LessEqual_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3489 · prototype

```
UE_INL_API bool UKismetMathLibrary::LessEqual_TimespanTimespan(FTimespan A,FTimespan B)
```

Комментарий исходника

```
Returns true if A is less than or equal to B (A <= B)
```

<a id="sym-1305047"></a>

## UKismetMathLibrary::GetDays

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3493 · prototype

```
UE_INL_API int32 UKismetMathLibrary::GetDays(FTimespan A)
```

Комментарий исходника

```
Returns the days component of A
```

<a id="sym-1305048"></a>

## UKismetMathLibrary::GetDuration

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3497 · prototype

```
UE_INL_API FTimespan UKismetMathLibrary::GetDuration(FTimespan A)
```

Комментарий исходника

```
Returns the absolute value of A
```

<a id="sym-1305049"></a>

## UKismetMathLibrary::GetHours

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3501 · prototype

```
UE_INL_API int32 UKismetMathLibrary::GetHours(FTimespan A)
```

Комментарий исходника

```
Returns the hours component of A
```

<a id="sym-1305050"></a>

## UKismetMathLibrary::GetMilliseconds

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3505 · prototype

```
UE_INL_API int32 UKismetMathLibrary::GetMilliseconds(FTimespan A)
```

Комментарий исходника

```
Returns the milliseconds component of A
```

<a id="sym-1305051"></a>

## UKismetMathLibrary::GetMinutes

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3509 · prototype

```
UE_INL_API int32 UKismetMathLibrary::GetMinutes(FTimespan A)
```

Комментарий исходника

```
Returns the minutes component of A
```

<a id="sym-1305052"></a>

## UKismetMathLibrary::GetSeconds

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3513 · prototype

```
UE_INL_API int32 UKismetMathLibrary::GetSeconds(FTimespan A)
```

Комментарий исходника

```
Returns the seconds component of A
```

<a id="sym-1305053"></a>

## UKismetMathLibrary::GetTotalDays

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3517 · prototype

```
UE_INL_API double UKismetMathLibrary::GetTotalDays(FTimespan A)
```

Комментарий исходника

```
Returns the total number of days in A
```

<a id="sym-1305054"></a>

## UKismetMathLibrary::GetTotalHours

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3521 · prototype

```
UE_INL_API double UKismetMathLibrary::GetTotalHours(FTimespan A)
```

Комментарий исходника

```
Returns the total number of hours in A
```

<a id="sym-1305055"></a>

## UKismetMathLibrary::GetTotalMilliseconds

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3525 · prototype

```
UE_INL_API double UKismetMathLibrary::GetTotalMilliseconds(FTimespan A)
```

Комментарий исходника

```
Returns the total number of milliseconds in A
```

<a id="sym-1305056"></a>

## UKismetMathLibrary::GetTotalMinutes

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3529 · prototype

```
UE_INL_API double UKismetMathLibrary::GetTotalMinutes(FTimespan A)
```

Комментарий исходника

```
Returns the total number of minutes in A
```

<a id="sym-1305057"></a>

## UKismetMathLibrary::GetTotalSeconds

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3533 · prototype

```
UE_INL_API double UKismetMathLibrary::GetTotalSeconds(FTimespan A)
```

Комментарий исходника

```
Returns the total number of seconds in A
```

<a id="sym-1305058"></a>

## UKismetMathLibrary::FromDays

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3537 · prototype

```
FTimespan UKismetMathLibrary::FromDays(double Days)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330386)

Комментарий исходника

```
Returns a time span that represents the specified number of days
```

<a id="sym-1305059"></a>

## UKismetMathLibrary::FromHours

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3541 · prototype

```
FTimespan UKismetMathLibrary::FromHours(double Hours)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330387)

Комментарий исходника

```
Returns a time span that represents the specified number of hours
```

<a id="sym-1305060"></a>

## UKismetMathLibrary::FromMilliseconds

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3545 · prototype

```
FTimespan UKismetMathLibrary::FromMilliseconds(double Milliseconds)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330390)

Комментарий исходника

```
Returns a time span that represents the specified number of milliseconds
```

<a id="sym-1305061"></a>

## UKismetMathLibrary::FromMinutes

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3549 · prototype

```
FTimespan UKismetMathLibrary::FromMinutes(double Minutes)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330388)

Комментарий исходника

```
Returns a time span that represents the specified number of minutes
```

<a id="sym-1305062"></a>

## UKismetMathLibrary::FromSeconds

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3553 · prototype

```
FTimespan UKismetMathLibrary::FromSeconds(double Seconds)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330389)

Комментарий исходника

```
Returns a time span that represents the specified number of seconds
```

<a id="sym-1305063"></a>

## UKismetMathLibrary::TimespanRatio

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3557 · prototype

```
UE_INL_API float UKismetMathLibrary::TimespanRatio(FTimespan A,FTimespan B)
```

Комментарий исходника

```
Returns the ratio between two time spans (A / B), handles zero values
```

<a id="sym-1305064"></a>

## UKismetMathLibrary::TimespanFromString

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3561 · prototype

```
UE_INL_API bool UKismetMathLibrary::TimespanFromString(FString TimespanString,FTimespan & Result)
```

Комментарий исходника

```
Converts a time span string to a Timespan object
```

<a id="sym-1305065"></a>

## UKismetMathLibrary::MakeQualifiedFrameTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3569 · prototype

```
FQualifiedFrameTime UKismetMathLibrary::MakeQualifiedFrameTime(FFrameNumber Frame,FFrameRate FrameRate,float SubFrame=0.f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330391)

Комментарий исходника

```
Creates a FQualifiedFrameTime out of a frame number, frame rate, and optional 0-1 clamped subframe.
```

<a id="sym-1305066"></a>

## UKismetMathLibrary::BreakQualifiedFrameTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3573 · prototype

```
void UKismetMathLibrary::BreakQualifiedFrameTime(const FQualifiedFrameTime & InFrameTime,FFrameNumber & Frame,FFrameRate & FrameRate,float & SubFrame)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330392)

Комментарий исходника

```
Breaks a FQualifiedFrameTime into its component parts again.
```

<a id="sym-1305067"></a>

## UKismetMathLibrary::MakeFrameRate

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3577 · prototype

```
FFrameRate UKismetMathLibrary::MakeFrameRate(int32 Numerator,int32 Denominator=1)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330393)

Комментарий исходника

```
Creates a FFrameRate from a Numerator and a Denominator. Enforces that the Denominator is at least one.
```

<a id="sym-1305068"></a>

## UKismetMathLibrary::BreakFrameRate

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3581 · prototype

```
void UKismetMathLibrary::BreakFrameRate(const FFrameRate & InFrameRate,int32 & Numerator,int32 & Denominator)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330394)

Комментарий исходника

```
Breaks a FFrameRate into a numerator and denominator.
```

<a id="sym-1305069"></a>

## UKismetMathLibrary::Conv_ByteToDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3587 · prototype

```
UE_INL_API double UKismetMathLibrary::Conv_ByteToDouble(uint8 InByte)
```

Комментарий исходника

```
Converts a byte to a float
```

<a id="sym-1305070"></a>

## UKismetMathLibrary::Conv_IntToDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3591 · prototype

```
UE_INL_API double UKismetMathLibrary::Conv_IntToDouble(int32 InInt)
```

Комментарий исходника

```
Converts an integer to a float
```

<a id="sym-1305071"></a>

## UKismetMathLibrary::Conv_IntToInt64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3595 · prototype

```
UE_INL_API int64 UKismetMathLibrary::Conv_IntToInt64(int32 InInt)
```

Комментарий исходника

```
Converts an integer to a 64 bit integer
```

<a id="sym-1305072"></a>

## UKismetMathLibrary::Conv_IntToByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3599 · prototype

```
UE_INL_API uint8 UKismetMathLibrary::Conv_IntToByte(int32 InInt)
```

Комментарий исходника

```
Converts an integer to a byte (if the integer is too large, returns the low 8 bits)
```

<a id="sym-1305073"></a>

## UKismetMathLibrary::Conv_Int64ToInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3603 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Conv_Int64ToInt(int64 InInt)
```

Комментарий исходника

```
Converts a 64 bit integer to a 32 bit integer (if the integer is too large, returns the low 32 bits)
```

<a id="sym-1305074"></a>

## UKismetMathLibrary::Conv_DoubleToFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3607 · prototype

```
UE_INL_API float UKismetMathLibrary::Conv_DoubleToFloat(double InDouble)
```

Комментарий исходника

```
Converts a 64 bit floating point to a 32 bit floating point (if the float is too large, returns the low 32 bits)
```

<a id="sym-1305075"></a>

## UKismetMathLibrary::Conv_FloatToDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3611 · prototype

```
UE_INL_API double UKismetMathLibrary::Conv_FloatToDouble(float InFloat)
```

Комментарий исходника

```
Converts a 32 bit floating point to a 64 bit floating point
```

<a id="sym-1305076"></a>

## UKismetMathLibrary::Conv_Int64ToByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3615 · prototype

```
UE_INL_API uint8 UKismetMathLibrary::Conv_Int64ToByte(int64 InInt)
```

Комментарий исходника

```
Converts a 64 bit integer to a byte (if the integer is too large, returns the low 8 bits)
```

<a id="sym-1305077"></a>

## UKismetMathLibrary::Conv_DoubleToInt64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3619 · prototype

```
UE_INL_API int64 UKismetMathLibrary::Conv_DoubleToInt64(double InDouble)
```

Комментарий исходника

```
Converts a float to a 64 bit integer
```

<a id="sym-1305078"></a>

## UKismetMathLibrary::Conv_Int64ToDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3623 · prototype

```
UE_INL_API double UKismetMathLibrary::Conv_Int64ToDouble(int64 InInt)
```

Комментарий исходника

```
Converts a 64 bit integer to a float
```

<a id="sym-1305079"></a>

## UKismetMathLibrary::Conv_IntToIntVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3627 · prototype

```
UE_INL_API FIntVector UKismetMathLibrary::Conv_IntToIntVector(int32 InInt)
```

Комментарий исходника

```
Converts an integer to an IntVector
```

<a id="sym-1305080"></a>

## UKismetMathLibrary::Conv_IntToIntVector2

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3631 · prototype

```
UE_INL_API FIntVector2 UKismetMathLibrary::Conv_IntToIntVector2(int32 InInt)
```

Комментарий исходника

```
Converts an integer to an IntVector2
```

<a id="sym-1305081"></a>

## UKismetMathLibrary::Conv_IntToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3635 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Conv_IntToVector(int32 InInt)
```

Комментарий исходника

```
Converts an integer to a FVector
```

<a id="sym-1305082"></a>

## UKismetMathLibrary::Conv_IntToBool

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3639 · prototype

```
UE_INL_API bool UKismetMathLibrary::Conv_IntToBool(int32 InInt)
```

Комментарий исходника

```
Converts a int to a bool
```

<a id="sym-1305083"></a>

## UKismetMathLibrary::Conv_BoolToInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3643 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Conv_BoolToInt(bool InBool)
```

Комментарий исходника

```
Converts a bool to an int
```

<a id="sym-1305084"></a>

## UKismetMathLibrary::Conv_BoolToDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3647 · prototype

```
UE_INL_API double UKismetMathLibrary::Conv_BoolToDouble(bool InBool)
```

Комментарий исходника

```
Converts a bool to a float (0.0 or 1.0)
```

<a id="sym-1305085"></a>

## UKismetMathLibrary::Conv_BoolToByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3651 · prototype

```
UE_INL_API uint8 UKismetMathLibrary::Conv_BoolToByte(bool InBool)
```

Комментарий исходника

```
Converts a bool to a byte
```

<a id="sym-1305086"></a>

## UKismetMathLibrary::Conv_ByteToInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3655 · prototype

```
UE_INL_API int32 UKismetMathLibrary::Conv_ByteToInt(uint8 InByte)
```

Комментарий исходника

```
Converts a byte to an integer
```

<a id="sym-1305087"></a>

## UKismetMathLibrary::Conv_ByteToInt64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3659 · prototype

```
UE_INL_API int64 UKismetMathLibrary::Conv_ByteToInt64(uint8 InByte)
```

Комментарий исходника

```
Converts a byte to an integer
```

<a id="sym-1305088"></a>

## UKismetMathLibrary::Conv_ColorToLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3663 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::Conv_ColorToLinearColor(FColor InColor)
```

Комментарий исходника

```
Converts a color to LinearColor
```

<a id="sym-1305089"></a>

## UKismetMathLibrary::Conv_IntVectorToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3667 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Conv_IntVectorToVector(const FIntVector & InIntVector)
```

Комментарий исходника

```
Converts an IntVector to a vector
```

<a id="sym-1305090"></a>

## UKismetMathLibrary::Conv_IntVector2ToVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3671 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Conv_IntVector2ToVector2D(const FIntVector2 & InIntVector2)
```

Комментарий исходника

```
Converts an IntVector2 to a vector2D
```

<a id="sym-1305091"></a>

## UKismetMathLibrary::Conv_DoubleToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3675 · prototype

```
UE_INL_API FVector UKismetMathLibrary::Conv_DoubleToVector(double InDouble)
```

Комментарий исходника

```
Converts a double into a vector, where each element is that float
```

<a id="sym-1305092"></a>

## UKismetMathLibrary::Conv_DoubleToVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3679 · prototype

```
UE_INL_API FVector2D UKismetMathLibrary::Conv_DoubleToVector2D(double InDouble)
```

Комментарий исходника

```
Convert a float into a vector, where each element is that float
```

<a id="sym-1305093"></a>

## UKismetMathLibrary::MakeBox

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3687 · prototype

```
UE_INL_API FBox UKismetMathLibrary::MakeBox(FVector Min,FVector Max)
```

Комментарий исходника

```
Makes an FBox from Min and Max and sets IsValid to true
```

<a id="sym-1305094"></a>

## UKismetMathLibrary::MakeBoxWithOrigin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3697 · prototype

```
FBox UKismetMathLibrary::MakeBoxWithOrigin(const FVector & Origin,const FVector & Extent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330423)

Комментарий исходника

```
Utility function to build an box from an Origin and Extent 

@param Origin The location of the bounding box.
@param Extent Half size of the bounding box.
@return A new axis-aligned bounding box.
```

<a id="sym-1305095"></a>

## UKismetMathLibrary::MakeOrientedBox

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3708 · prototype

```
FOrientedBox UKismetMathLibrary::MakeOrientedBox(FVector Origin,FRotator Orientation,FVector Extent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330424)

Комментарий исходника

```
Makes an FOrientedBox from Center, Orientation and Extent 

@param Origin The center of the box
@param Orientation The rotation of the box
@param Extent The half-size of the box
@return A new oriented bounding box
```

<a id="sym-1305096"></a>

## UKismetMathLibrary::Box_IsInside

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3719 · prototype

```
bool UKismetMathLibrary::Box_IsInside(const FBox & InnerTest,const FBox & OuterTest)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330425)

Комментарий исходника

```
Returns true if the InnerTest Box is is completely inside of the OuterTest Box

@param InnerTest		The box to check if it is on the inside
@param OuterTest		The box to check if InnerTest is within.

@return True if InnerTest Box is is completely inside of OuterTest Box
```

<a id="sym-1305097"></a>

## UKismetMathLibrary::Box_IsInsideOrOn

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3730 · prototype

```
bool UKismetMathLibrary::Box_IsInsideOrOn(const FBox & InnerTest,const FBox & OuterTest)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330426)

Комментарий исходника

```
Returns true if the InnerTest Box is is completely inside or on OuterTest Box

@param InnerTest		The box to check if it is on the inside
@param OuterTest		The box to check if InnerTest is within or on.

@return True if InnerTest Box is is completely inside of or on OuterTest Box
```

<a id="sym-1305098"></a>

## UKismetMathLibrary::Box_IsPointInside

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3743 · prototype

```
bool UKismetMathLibrary::Box_IsPointInside(const FBox & Box,const FVector & Point)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330427)

Комментарий исходника

```
Checks whether the given location is inside this box.

@param Box	The box to test
@param Point The location to test for inside the bounding volume.
@return true if location is inside this volume.

@note  This function assumes boxes have open bounds, i.e. points lying on the border of the box are not inside.
       Use IsPointInBox_Box to include borders in the test.
```

<a id="sym-1305099"></a>

## UKismetMathLibrary::Box_Intersects

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3757 · prototype

```
bool UKismetMathLibrary::Box_Intersects(const FBox & A,const FBox & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330428)

Комментарий исходника

```
Checks whether the given bounding box A intersects this bounding box B.

@param A The bounding box to check intersection against
@param B The bounding box to intersect with.

@return true if the boxes intersect, false otherwise.

@note  This function assumes boxes have closed bounds, i.e. boxes with
       coincident borders on any edge will overlap.
```

<a id="sym-1305100"></a>

## UKismetMathLibrary::Box_ExpandBy

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3767 · prototype

```
FBox UKismetMathLibrary::Box_ExpandBy(const FBox & Box,const FVector & Negative,const FVector & Positive)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330429)

Комментарий исходника

```
Returns a box of increased size.

@param Negative The size to increase the volume by in the negative direction (positive values move the bounds outwards)
@param Positive The size to increase the volume by in the positive direction (positive values move the bounds outwards)
@return A new bounding box.
```

<a id="sym-1305101"></a>

## UKismetMathLibrary::Box_Overlap

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3778 · prototype

```
FBox UKismetMathLibrary::Box_Overlap(const FBox & A,const FBox & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330430)

Комментарий исходника

```
Returns the overlap TBox<T> of two boxes

@param A		The bounding box to test
@param B		The bounding box to test overlap against

@return the overlap box. It can be 0 if they don't overlap
```

<a id="sym-1305102"></a>

## UKismetMathLibrary::Box_GetClosestPointTo

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3788 · prototype

```
FVector UKismetMathLibrary::Box_GetClosestPointTo(const FBox & Box,const FVector & Point)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330431)

Комментарий исходника

```
Calculates the closest point on or inside the box to a given point in space.

@param Box	The box to check if the point is inside of
@param Point	The point in space
@return The closest point on or inside the box.
```

<a id="sym-1305103"></a>

## UKismetMathLibrary::MakeBox2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3796 · prototype

```
UE_INL_API FBox2D UKismetMathLibrary::MakeBox2D(FVector2D Min,FVector2D Max)
```

Комментарий исходника

```
Makes an FBox2D from Min and Max and sets IsValid to true
```

<a id="sym-1305104"></a>

## UKismetMathLibrary::MakeBoxSphereBounds

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3805 · prototype

```
UE_INL_API FBoxSphereBounds UKismetMathLibrary::MakeBoxSphereBounds(FVector Origin,FVector BoxExtent,float SphereRadius)
```

Комментарий исходника

```
Makes an FBoxSphereBounds given an origin, extent, and radius
```

<a id="sym-1305105"></a>

## UKismetMathLibrary::BreakBoxSphereBounds

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3809 · prototype

```
UE_INL_API void UKismetMathLibrary::BreakBoxSphereBounds(const FBoxSphereBounds & InBoxSphereBounds,FVector & Origin,FVector & BoxExtent,float & SphereRadius)
```

Комментарий исходника

```
Breaks an FBoxSphereBounds into origin, extent, and radius
```

<a id="sym-1305106"></a>

## UKismetMathLibrary::MakeRandomStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3818 · prototype

```
FRandomStream UKismetMathLibrary::MakeRandomStream(int32 InitialSeed)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330441)

Комментарий исходника

```
Makes a SRand-based random number generator
```

<a id="sym-1305107"></a>

## UKismetMathLibrary::MakeRandomStreamFromLocation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3828 · prototype

```
FRandomStream UKismetMathLibrary::MakeRandomStreamFromLocation(const FVector & Location,float DistanceInterval=200.f,bool bIncludeZ=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330442)

Комментарий исходника

```
Makes a random stream that will generate deterministic values, optionally grouping outputs within cells on a grid

@param Location			The input location to return the stream for
@param DistanceInterval	If non-zero, the grid size for which all locations within a grid cell will return the same random stream
@param bIncludeZ			Whether to factor in the Z-coordinate of the input location
```

<a id="sym-1305108"></a>

## UKismetMathLibrary::BreakRandomStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3832 · prototype

```
void UKismetMathLibrary::BreakRandomStream(const FRandomStream & InRandomStream,int32 & InitialSeed)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330440)

Комментарий исходника

```
Breaks apart a random number generator
```

<a id="sym-1305109"></a>

## UKismetMathLibrary::SelectString

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3836 · prototype

```
UE_INL_API FString UKismetMathLibrary::SelectString(const FString & A,const FString & B,bool bPickA)
```

Комментарий исходника

```
If bPickA is true, A is returned, otherwise B is
```

<a id="sym-1305110"></a>

## UKismetMathLibrary::SelectText

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3840 · prototype

```
UE_INL_API FText UKismetMathLibrary::SelectText(const FText A,const FText B,bool bPickA)
```

Комментарий исходника

```
If bPickA is true, A is returned, otherwise B is
```

<a id="sym-1305111"></a>

## UKismetMathLibrary::SelectName

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3844 · prototype

```
UE_INL_API FName UKismetMathLibrary::SelectName(const FName A,const FName B,bool bPickA)
```

Комментарий исходника

```
If bPickA is true, A is returned, otherwise B is
```

<a id="sym-1305112"></a>

## UKismetMathLibrary::SelectInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3848 · prototype

```
UE_INL_API int32 UKismetMathLibrary::SelectInt(int32 A,int32 B,bool bPickA)
```

Комментарий исходника

```
If bPickA is true, A is returned, otherwise B is
```

<a id="sym-1305113"></a>

## UKismetMathLibrary::SelectFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3852 · prototype

```
UE_INL_API double UKismetMathLibrary::SelectFloat(double A,double B,bool bPickA)
```

Комментарий исходника

```
If bPickA is true, A is returned, otherwise B is
```

<a id="sym-1305114"></a>

## UKismetMathLibrary::SelectVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3856 · prototype

```
UE_INL_API FVector UKismetMathLibrary::SelectVector(FVector A,FVector B,bool bPickA)
```

Комментарий исходника

```
If bPickA is true, A is returned, otherwise B is
```

<a id="sym-1305115"></a>

## UKismetMathLibrary::SelectRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3860 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::SelectRotator(FRotator A,FRotator B,bool bPickA)
```

Комментарий исходника

```
If bPickA is true, A is returned, otherwise B is
```

<a id="sym-1305116"></a>

## UKismetMathLibrary::SelectColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3864 · prototype

```
UE_INL_API FLinearColor UKismetMathLibrary::SelectColor(FLinearColor A,FLinearColor B,bool bPickA)
```

Комментарий исходника

```
If bPickA is true, A is returned, otherwise B is
```

<a id="sym-1305117"></a>

## UKismetMathLibrary::SelectTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3868 · prototype

```
UE_INL_API FTransform UKismetMathLibrary::SelectTransform(const FTransform & A,const FTransform & B,bool bPickA)
```

Комментарий исходника

```
If bPickA is true, A is returned, otherwise B is
```

<a id="sym-1305118"></a>

## UKismetMathLibrary::SelectObject

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3872 · prototype

```
UE_INL_API UObject * UKismetMathLibrary::SelectObject(UObject * A,UObject * B,bool bSelectA)
```

Комментарий исходника

```
If bPickA is true, A is returned, otherwise B is
```

<a id="sym-1305119"></a>

## UKismetMathLibrary::SelectClass

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3876 · prototype

```
UE_INL_API UClass * UKismetMathLibrary::SelectClass(UClass * A,UClass * B,bool bSelectA)
```

Комментарий исходника

```
If bPickA is true, A is returned, otherwise B is
```

<a id="sym-1305120"></a>

## UKismetMathLibrary::EqualEqual_ObjectObject

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3885 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_ObjectObject(class UObject * A,class UObject * B)
```

Комментарий исходника

```
Returns true if A and B are equal (A == B)
```

<a id="sym-1305121"></a>

## UKismetMathLibrary::NotEqual_ObjectObject

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3889 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_ObjectObject(class UObject * A,class UObject * B)
```

Комментарий исходника

```
Returns true if A and B are not equal (A != B)
```

<a id="sym-1305122"></a>

## UKismetMathLibrary::EqualEqual_ClassClass

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3897 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_ClassClass(class UClass * A,class UClass * B)
```

Комментарий исходника

```
Returns true if A and B are equal (A == B)
```

<a id="sym-1305123"></a>

## UKismetMathLibrary::NotEqual_ClassClass

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3901 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_ClassClass(class UClass * A,class UClass * B)
```

Комментарий исходника

```
Returns true if A and B are not equal (A != B)
```

<a id="sym-1305124"></a>

## UKismetMathLibrary::ClassIsChildOf

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3910 · prototype

```
bool UKismetMathLibrary::ClassIsChildOf(TSubclassOf<class UObject> TestClass,TSubclassOf<class UObject> ParentClass)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330378)

Комментарий исходника

```
Determine if a class is a child of another class.

@return	true if TestClass == ParentClass, or if TestClass is a child of ParentClass; false otherwise, or if either
		the value for either parameter is 'None'.
```

<a id="sym-1305125"></a>

## UKismetMathLibrary::EqualEqual_NameName

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3919 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_NameName(FName A,FName B)
```

Комментарий исходника

```
Returns true if A and B are equal (A == B)
```

<a id="sym-1305126"></a>

## UKismetMathLibrary::NotEqual_NameName

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3923 · prototype

```
UE_INL_API bool UKismetMathLibrary::NotEqual_NameName(FName A,FName B)
```

Комментарий исходника

```
Returns true if A and B are not equal (A != B)
```

<a id="sym-1305127"></a>

## UKismetMathLibrary::MakeTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3932 · prototype

```
UE_INL_API FTransform UKismetMathLibrary::MakeTransform(FVector Location,FRotator Rotation,FVector Scale=FVector (1,1,1))
```

Комментарий исходника

```
Make a transform from location, rotation and scale
```

<a id="sym-1305128"></a>

## UKismetMathLibrary::BreakTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3936 · prototype

```
UE_INL_API void UKismetMathLibrary::BreakTransform(const FTransform & InTransform,FVector & Location,FRotator & Rotation,FVector & Scale)
```

Комментарий исходника

```
Breaks apart a transform into location, rotation and scale
```

<a id="sym-1305129"></a>

## UKismetMathLibrary::EqualEqual_TransformTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3940 · prototype

```
UE_INL_API bool UKismetMathLibrary::EqualEqual_TransformTransform(const FTransform & A,const FTransform & B)
```

Комментарий исходника

```
Returns true if transform A is equal to transform B
```

<a id="sym-1305130"></a>

## UKismetMathLibrary::NearlyEqual_TransformTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3949 · prototype

```
bool UKismetMathLibrary::NearlyEqual_TransformTransform(const FTransform & A,const FTransform & B,float LocationTolerance=1.e-4f,float RotationTolerance=1.e-4f,float Scale3DTolerance=1.e-4f)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330375)

Комментарий исходника

```
Returns true if transform A is nearly equal to B 
@param LocationTolerance	How close position of transforms need to be to be considered equal
@param RotationTolerance	How close rotations of transforms need to be to be considered equal
@param Scale3DTolerance		How close scale of transforms need to be to be considered equal
```

<a id="sym-1305131"></a>

## UKismetMathLibrary::ComposeTransforms

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3963 · prototype

```
UE_INL_API FTransform UKismetMathLibrary::ComposeTransforms(const FTransform & A,const FTransform & B)
```

Комментарий исходника

```
Compose two transforms in order: A * B.

Order matters when composing transforms:
A * B will yield a transform that logically first applies A then B to any subsequent transformation.

Example: LocalToWorld = ComposeTransforms(DeltaRotation, LocalToWorld) will change rotation in local space by DeltaRotation.
Example: LocalToWorld = ComposeTransforms(LocalToWorld, DeltaRotation) will change rotation in world space by DeltaRotation.

@return New transform: A * B
```

<a id="sym-1305132"></a>

## UKismetMathLibrary::TransformLocation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3970 · prototype

```
UE_INL_API FVector UKismetMathLibrary::TransformLocation(const FTransform & T,FVector Location)
```

Комментарий исходника

```
Transform a position by the supplied transform.
For example, if T was an object's transform, this would transform a position from local space to world space.
```

<a id="sym-1305133"></a>

## UKismetMathLibrary::TransformDirection

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3977 · prototype

```
UE_INL_API FVector UKismetMathLibrary::TransformDirection(const FTransform & T,FVector Direction)
```

Комментарий исходника

```
Transform a direction vector by the supplied transform - will not change its length. 
For example, if T was an object's transform, this would transform a direction from local space to world space.
```

<a id="sym-1305134"></a>

## UKismetMathLibrary::TransformRotation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3984 · prototype

```
FRotator UKismetMathLibrary::TransformRotation(const FTransform & T,FRotator Rotation)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330362)

Комментарий исходника

```
Transform a rotator by the supplied transform. 
For example, if T was an object's transform, this would transform a rotation from local space to world space.
```

<a id="sym-1305135"></a>

## UKismetMathLibrary::InverseTransformLocation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3991 · prototype

```
UE_INL_API FVector UKismetMathLibrary::InverseTransformLocation(const FTransform & T,FVector Location)
```

Комментарий исходника

```
Transform a position by the inverse of the supplied transform.
For example, if T was an object's transform, this would transform a position from world space to local space.
```

<a id="sym-1305136"></a>

## UKismetMathLibrary::InverseTransformDirection

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 3998 · prototype

```
UE_INL_API FVector UKismetMathLibrary::InverseTransformDirection(const FTransform & T,FVector Direction)
```

Комментарий исходника

```
Transform a direction vector by the inverse of the supplied transform - will not change its length.
For example, if T was an object's transform, this would transform a direction from world space to local space.
```

<a id="sym-1305137"></a>

## UKismetMathLibrary::InverseTransformRotation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4005 · prototype

```
FRotator UKismetMathLibrary::InverseTransformRotation(const FTransform & T,FRotator Rotation)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330363)

Комментарий исходника

```
Transform a rotator by the inverse of the supplied transform. 
For example, if T was an object's transform, this would transform a rotation from world space to local space.
```

<a id="sym-1305138"></a>

## UKismetMathLibrary::MakeRelativeTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4018 · prototype

```
UE_INL_API FTransform UKismetMathLibrary::MakeRelativeTransform(const FTransform & A,const FTransform & RelativeTo)
```

Комментарий исходника

```
Computes a relative transform of one transform compared to another.

Example: ChildOffset = MakeRelativeTransform(Child.GetActorTransform(), Parent.GetActorTransform())
This computes the relative transform of the Child from the Parent.

@param		A				The object's transform
@param		RelativeTo		The transform the result is relative to (in the same space as A)
@return		The new relative transform
```

<a id="sym-1305139"></a>

## UKismetMathLibrary::InvertTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4029 · prototype

```
UE_INL_API FTransform UKismetMathLibrary::InvertTransform(const FTransform & T)
```

Комментарий исходника

```
Returns the inverse of the given transform T.

Example: Given a LocalToWorld transform, WorldToLocal will be returned.

@param	T	The transform you wish to invert
@return	The inverse of T.
```

<a id="sym-1305140"></a>

## UKismetMathLibrary::TLerp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4033 · prototype

```
FTransform UKismetMathLibrary::TLerp(const FTransform & A,const FTransform & B,float Alpha,TEnumAsByte<ELerpInterpolationMode::Type> InterpMode=ELerpInterpolationMode::QuatInterp)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330372)

Комментарий исходника

```
Linearly interpolates between A and B based on Alpha (100% of A when Alpha=0 and 100% of B when Alpha=1).
```

<a id="sym-1305141"></a>

## UKismetMathLibrary::TEase

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4037 · prototype

```
FTransform UKismetMathLibrary::TEase(const FTransform & A,const FTransform & B,float Alpha,TEnumAsByte<EEasingFunc::Type> EasingFunc,float BlendExp=2,int32 Steps=2)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330373)

Комментарий исходника

```
Ease between A and B using a specified easing function.
```

<a id="sym-1305142"></a>

## UKismetMathLibrary::TInterpTo

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4049 · prototype

```
FTransform UKismetMathLibrary::TInterpTo(const FTransform & Current,const FTransform & Target,float DeltaTime,float InterpSpeed)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330374)

Комментарий исходника

```
Tries to reach Target transform based on distance from Current position, giving a nice smooth feeling when tracking a position.

@param		Current			Actual transform
@param		Target			Target transform
@param		DeltaTime		Time since last tick
@param		InterpSpeed		Interpolation speed, if the speed given is 0, then jump to the target.
@return		New interpolated transform
```

<a id="sym-1305143"></a>

## UKismetMathLibrary::Transform_Determinant

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4053 · prototype

```
float UKismetMathLibrary::Transform_Determinant(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330376)

Комментарий исходника

```
Calculates the determinant of the transform (converts to FMatrix internally)
```

<a id="sym-1305144"></a>

## UKismetMathLibrary::Conv_TransformToMatrix

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4057 · prototype

```
FMatrix UKismetMathLibrary::Conv_TransformToMatrix(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330377)

Комментарий исходника

```
Converts a Transform to a Matrix with scale
```

<a id="sym-1305145"></a>

## UKismetMathLibrary::FInterpTo

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4074 · prototype

```
UE_INL_API double UKismetMathLibrary::FInterpTo(double Current,double Target,double DeltaTime,double InterpSpeed)
```

Комментарий исходника

```
Tries to reach Target based on distance from Current position, giving a nice smooth feeling when tracking a position.

@param		Current			Actual position
@param		Target			Target position
@param		DeltaTime		Time since last tick
@param		InterpSpeed		Interpolation speed, if the speed given is 0, then jump to the target.
@return		New interpolated position
```

<a id="sym-1305146"></a>

## UKismetMathLibrary::FInterpTo_Constant

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4086 · prototype

```
UE_INL_API double UKismetMathLibrary::FInterpTo_Constant(double Current,double Target,double DeltaTime,double InterpSpeed)
```

Комментарий исходника

```
Tries to reach Target at a constant rate.

@param		Current			Actual position
@param		Target			Target position
@param		DeltaTime		Time since last tick
@param		InterpSpeed		Interpolation speed
@return		New interpolated position
```

<a id="sym-1305147"></a>

## UKismetMathLibrary::RInterpTo

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4098 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::RInterpTo(FRotator Current,FRotator Target,float DeltaTime,float InterpSpeed)
```

Комментарий исходника

```
Tries to reach Target rotation based on Current rotation, giving a nice smooth feeling when rotating to Target rotation.

@param		Current			Actual rotation
@param		Target			Target rotation
@param		DeltaTime		Time since last tick
@param		InterpSpeed		Interpolation speed, if the speed given is 0, then jump to the target.
@return		New interpolated position
```

<a id="sym-1305148"></a>

## UKismetMathLibrary::RInterpTo_Constant

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4110 · prototype

```
UE_INL_API FRotator UKismetMathLibrary::RInterpTo_Constant(FRotator Current,FRotator Target,float DeltaTime,float InterpSpeed)
```

Комментарий исходника

```
Tries to reach Target rotation at a constant rate.

@param		Current			Actual rotation
@param		Target			Target rotation
@param		DeltaTime		Time since last tick
@param		InterpSpeed		Interpolation speed
@return		New interpolated position
```

<a id="sym-1305149"></a>

## UKismetMathLibrary::FloatSpringInterp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4129 · prototype

```
float UKismetMathLibrary::FloatSpringInterp(float Current,float Target,FFloatSpringState & SpringState,float Stiffness,float CriticalDampingFactor,float DeltaTime,float Mass=1.f,float TargetVelocityAmount=1.f,bool bClamp=false,float MinValue=-1.f,float MaxValue=1.f,bool bInitializeFromTarget=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330346)

Комментарий исходника

```
Uses a simple spring model to interpolate a float from Current to Target.

@param Current               Current value
@param Target                Target value
@param SpringState           Data related to spring model (velocity, error, etc..) - Create a unique variable per spring
@param Stiffness             How stiff the spring model is (more stiffness means more oscillation around the target value)
@param CriticalDampingFactor How much damping to apply to the spring (0 means no damping, 1 means critically damped which means no oscillation)
@param DeltaTime             Time difference since the last update
@param Mass                  Multiplier that acts like mass on a spring
@param TargetVelocityAmount  If 1 then the target velocity will be calculated and used, which results following the target more closely/without lag. Values down to zero (recommended when using this to smooth data) will progressively disable this effect.
@param bClamp                Whether to use the Min/Max values to clamp the motion
@param MinValue              Clamps the minimum output value and cancels the velocity if it reaches this limit
@param MaxValue              Clamps the maximum output value and cancels the velocity if it reaches this limit
@param bInitializeFromTarget If set then the current value will be set from the target on the first update
```

<a id="sym-1305150"></a>

## UKismetMathLibrary::ResetFloatSpringState

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4137 · prototype

```
void UKismetMathLibrary::ResetFloatSpringState(FFloatSpringState & SpringState)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330351)

Комментарий исходника

```
Resets the state of a float spring
```

<a id="sym-1305151"></a>

## UKismetMathLibrary::ResetVectorSpringState

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4141 · prototype

```
void UKismetMathLibrary::ResetVectorSpringState(FVectorSpringState & SpringState)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330352)

Комментарий исходника

```
Resets the state of a vector spring
```

<a id="sym-1305152"></a>

## UKismetMathLibrary::ResetQuaternionSpringState

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4145 · prototype

```
void UKismetMathLibrary::ResetQuaternionSpringState(FQuaternionSpringState & SpringState)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330353)

Комментарий исходника

```
Resets the state of a quaternion spring
```

<a id="sym-1305153"></a>

## UKismetMathLibrary::SetFloatSpringStateVelocity

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4149 · prototype

```
void UKismetMathLibrary::SetFloatSpringStateVelocity(FFloatSpringState & SpringState,float Velocity)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330354)

Комментарий исходника

```
Sets the state velocity of a float spring
```

<a id="sym-1305154"></a>

## UKismetMathLibrary::SetVectorSpringStateVelocity

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4153 · prototype

```
void UKismetMathLibrary::SetVectorSpringStateVelocity(FVectorSpringState & SpringState,FVector Velocity)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330355)

Комментарий исходника

```
Sets the state velocity of a vector spring
```

<a id="sym-1305155"></a>

## UKismetMathLibrary::SetQuaternionSpringStateAngularVelocity

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4157 · prototype

```
void UKismetMathLibrary::SetQuaternionSpringStateAngularVelocity(FQuaternionSpringState & SpringState,FVector AngularVelocity)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330356)

Комментарий исходника

```
Sets the state angular velocity of a quaternion spring
```

<a id="sym-1305156"></a>

## UKismetMathLibrary::RandomIntegerFromStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4165 · prototype

```
int32 UKismetMathLibrary::RandomIntegerFromStream(const FRandomStream & Stream,int32 Max)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330404)

Комментарий исходника

```
Returns a uniformly distributed random number between 0 and Max - 1
```

<a id="sym-1305157"></a>

## UKismetMathLibrary::RandomIntegerInRangeFromStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4169 · prototype

```
int32 UKismetMathLibrary::RandomIntegerInRangeFromStream(const FRandomStream & Stream,int32 Min,int32 Max)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330405)

Комментарий исходника

```
Return a random integer between Min and Max (>= Min and <= Max)
```

<a id="sym-1305158"></a>

## UKismetMathLibrary::RandomBoolFromStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4173 · prototype

```
bool UKismetMathLibrary::RandomBoolFromStream(const FRandomStream & Stream)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330408)

Комментарий исходника

```
Returns a random bool
```

<a id="sym-1305159"></a>

## UKismetMathLibrary::RandomFloatFromStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4177 · prototype

```
float UKismetMathLibrary::RandomFloatFromStream(const FRandomStream & Stream)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330409)

Комментарий исходника

```
Returns a random float between 0 and 1
```

<a id="sym-1305160"></a>

## UKismetMathLibrary::RandomFloatInRangeFromStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4181 · prototype

```
float UKismetMathLibrary::RandomFloatInRangeFromStream(const FRandomStream & Stream,float Min,float Max)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330410)

Комментарий исходника

```
Generate a random number between Min and Max
```

<a id="sym-1305161"></a>

## UKismetMathLibrary::RandomUnitVectorFromStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4185 · prototype

```
FVector UKismetMathLibrary::RandomUnitVectorFromStream(const FRandomStream & Stream)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330411)

Комментарий исходника

```
Returns a random vector with length of 1.0
```

<a id="sym-1305162"></a>

## UKismetMathLibrary::RandomPointInBoundingBoxFromStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4189 · prototype

```
FVector UKismetMathLibrary::RandomPointInBoundingBoxFromStream(const FRandomStream & Stream,const FVector Center,const FVector HalfSize)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330412)

Комментарий исходника

```
Returns a random point within the specified bounding box using the first vector as an origin and the second as the half size of the AABB.
```

<a id="sym-1305163"></a>

## UKismetMathLibrary::RandomPointInBoundingBoxFromStream_Box

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4193 · prototype

```
FVector UKismetMathLibrary::RandomPointInBoundingBoxFromStream_Box(const FRandomStream & Stream,const FBox Box)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330413)

Комментарий исходника

```
Returns a random point within the specified bounding box.
```

<a id="sym-1305164"></a>

## UKismetMathLibrary::RandomRotatorFromStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4197 · prototype

```
FRotator UKismetMathLibrary::RandomRotatorFromStream(const FRandomStream & Stream,bool bRoll)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330414)

Комментарий исходника

```
Create a random rotation
```

<a id="sym-1305165"></a>

## UKismetMathLibrary::ResetRandomStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4201 · prototype

```
void UKismetMathLibrary::ResetRandomStream(const FRandomStream & Stream)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330415)

Комментарий исходника

```
Reset a random stream
```

<a id="sym-1305166"></a>

## UKismetMathLibrary::SeedRandomStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4205 · prototype

```
void UKismetMathLibrary::SeedRandomStream(FRandomStream & Stream)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330416)

Комментарий исходника

```
Create a new random seed for a random stream
```

<a id="sym-1305167"></a>

## UKismetMathLibrary::SetRandomStreamSeed

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4209 · prototype

```
void UKismetMathLibrary::SetRandomStreamSeed(FRandomStream & Stream,int32 NewSeed)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330417)

Комментарий исходника

```
Set the seed of a random stream to a specific number
```

<a id="sym-1305168"></a>

## UKismetMathLibrary::RandomUnitVectorInConeInRadiansFromStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4218 · prototype

```
FVector UKismetMathLibrary::RandomUnitVectorInConeInRadiansFromStream(const FRandomStream & Stream,const FVector & ConeDir,float ConeHalfAngleInRadians)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330443)

Комментарий исходника

```
Returns a random vector with length of 1, within the specified cone, with uniform random distribution.
@param ConeDir					The base "center" direction of the cone.
@param ConeHalfAngleInRadians	The half-angle of the cone (from ConeDir to edge), in radians.
@param Stream					The random stream from which to obtain the vector.
```

<a id="sym-1305169"></a>

## UKismetMathLibrary::RandomUnitVectorInConeInDegreesFromStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4227 · function

```
FVector UKismetMathLibrary::RandomUnitVectorInConeInDegreesFromStream(const FRandomStream & Stream,const FVector & ConeDir,float ConeHalfAngleInDegrees)
```

AST · строки 4227–4230

```
4229 Возвращает RandomUnitVectorInConeInRadiansFromStream(Stream, ConeDir, FMath::DegreesToRadians(ConeHalfAngleInDegrees))
```

<a id="sym-1305170"></a>

## UKismetMathLibrary::RandomUnitVectorInEllipticalConeInRadiansFromStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4241 · prototype

```
FVector UKismetMathLibrary::RandomUnitVectorInEllipticalConeInRadiansFromStream(const FRandomStream & Stream,const FVector & ConeDir,float MaxYawInRadians,float MaxPitchInRadians)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330444)

Комментарий исходника

```
Returns a random vector with length of 1, within the specified cone, with uniform random distribution.
The shape of the cone can be modified according to the yaw and pitch angles.

@param MaxYawInRadians	The yaw angle of the cone (from ConeDir to horizontal edge), in radians.
@param MaxPitchInRadians	The pitch angle of the cone (from ConeDir to vertical edge), in radians.
@param Stream				The random stream from which to obtain the vector.
```

<a id="sym-1305171"></a>

## UKismetMathLibrary::RandomUnitVectorInEllipticalConeInDegreesFromStream

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4252 · function

```
FVector UKismetMathLibrary::RandomUnitVectorInEllipticalConeInDegreesFromStream(const FRandomStream & Stream,const FVector & ConeDir,float MaxYawInDegrees,float MaxPitchInDegrees)
```

AST · строки 4252–4255

```
4254 Возвращает RandomUnitVectorInEllipticalConeInRadiansFromStream(Stream, ConeDir, FMath::DegreesToRadians(MaxYawInDegrees), FMath::DegreesToRadians(MaxPitchInDegrees))
```

<a id="sym-1305172"></a>

## UKismetMathLibrary::PerlinNoise1D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4265 · prototype

```
float UKismetMathLibrary::PerlinNoise1D(const float Value)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330445)

Комментарий исходника

```
Generates a 1D Perlin noise from the given value.  Returns a continuous random value between -1.0 and 1.0.

@param	Value	The input value that Perlin noise will be generated from.  This is usually a steadily incrementing time value.

@return	Perlin noise in the range of -1.0 to 1.0
```

<a id="sym-1305173"></a>

## UKismetMathLibrary::MinAreaRectangle

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4285 · prototype

```
void UKismetMathLibrary::MinAreaRectangle(UObject * WorldContextObject,const TArray<FVector> & InPoints,const FVector & SampleSurfaceNormal,FVector & OutRectCenter,FRotator & OutRectRotation,float & OutRectLengthX,float & OutRectLengthY,bool bDebugDraw=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330418)

Комментарий исходника

```
Finds the minimum area rectangle that encloses a set of coplanar points.
Uses the exhaustive search algorithm in http://www.geometrictools.com/Documentation/MinimumAreaRectangle.pdf

@param	WorldContextObject - Pointer to world context; only used when debug draw is enabled
@param	InPoints - Points to enclose in the rectangle; need to be within the same plane for correct results
@param	SampleSurfaceNormal - Normal indicating the surface direction for the points
@param	OutRectCenter - Translation for the output rectangle from the origin
@param	OutRectRotation - Rotation for the output rectangle from the XY plane
@param	OutRectLengthX - Length of the output rectangle along the X axis before rotation
@param	OutRectLengthY - Length of the output rectangle along the Y axis before rotation
@param	bDebugDraw - Draws the output rectangle for debugging purposes provided the world context is set as well
```

<a id="sym-1305174"></a>

## UKismetMathLibrary::PointsAreCoplanar

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4297 · prototype

```
UE_INL_API bool UKismetMathLibrary::PointsAreCoplanar(const TArray<FVector> & Points,float Tolerance=0.1f)
```

Комментарий исходника

```
Determines whether a given set of points are coplanar, with a tolerance. Any three points or less are always coplanar.

@param Points - The set of points to determine coplanarity for.
@param Tolerance - Larger numbers means more variance is allowed.

@return Whether the points are relatively coplanar, based on the tolerance
```

<a id="sym-1305175"></a>

## UKismetMathLibrary::IsPointInBox

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4308 · prototype

```
bool UKismetMathLibrary::IsPointInBox(FVector Point,FVector BoxOrigin,FVector BoxExtent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330421)

Комментарий исходника

```
Determines whether the given point is in a box. Includes points on the box.

@param Point			Point to test
@param BoxOrigin		Origin of the box
@param BoxExtent		Extents of the box (distance in each axis from origin)
@return Whether the point is in the box.
```

<a id="sym-1305176"></a>

## UKismetMathLibrary::IsPointInBox_Box

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4318 · prototype

```
bool UKismetMathLibrary::IsPointInBox_Box(FVector Point,FBox Box)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330422)

Комментарий исходника

```
Determines whether the given point is in a box. Includes points on the box.

@param Point			Point to test
@param Box			Box to test against
@return Whether the point is in the box.
```

<a id="sym-1305177"></a>

## UKismetMathLibrary::GetBoxVolume

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4326 · prototype

```
double UKismetMathLibrary::GetBoxVolume(const FBox & InBox)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330432)

Комментарий исходника

```
Gets the volume of this box.

@return The box volume.
```

<a id="sym-1305178"></a>

## UKismetMathLibrary::GetBoxSize

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4334 · prototype

```
FVector UKismetMathLibrary::GetBoxSize(const FBox & InBox)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330433)

Комментарий исходника

```
Gets the size of this box.

@return The box size.
```

<a id="sym-1305179"></a>

## UKismetMathLibrary::GetBoxCenter

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4342 · prototype

```
FVector UKismetMathLibrary::GetBoxCenter(const FBox & InBox)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330434)

Комментарий исходника

```
Gets the center point of this box.

@return The center point.
```

<a id="sym-1305180"></a>

## UKismetMathLibrary::IsPointInBoxWithTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4353 · prototype

```
bool UKismetMathLibrary::IsPointInBoxWithTransform(FVector Point,const FTransform & BoxWorldTransform,FVector BoxExtent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330435)

Комментарий исходника

```
Determines whether a given point is in a box with a given transform. Includes points on the box.

@param Point				Point to test
@param BoxWorldTransform	Component-to-World transform of the box.
@param BoxExtent			Extents of the box (distance in each axis from origin), in component space.
@return Whether the point is in the box.
```

<a id="sym-1305181"></a>

## UKismetMathLibrary::IsPointInBoxWithTransform_Box

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4364 · prototype

```
bool UKismetMathLibrary::IsPointInBoxWithTransform_Box(FVector Point,const FTransform & BoxWorldTransform,FBox BoxExtent)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330436)

Комментарий исходника

```
Determines whether a given point is in a box with a given transform. Includes points on the box.

@param Point				Point to test
@param BoxWorldTransform	Component-to-World transform of the box.
@param Box				Box to test agains in component space.
@return Whether the point is in the box.
```

<a id="sym-1305182"></a>

## UKismetMathLibrary::GetSlopeDegreeAngles

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4376 · prototype

```
void UKismetMathLibrary::GetSlopeDegreeAngles(const FVector & MyRightYAxis,const FVector & FloorNormal,const FVector & UpVector,float & OutSlopePitchDegreeAngle,float & OutSlopeRollDegreeAngle)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330437)

Комментарий исходника

```
Returns Slope Pitch and Roll angles in degrees based on the following information: 

@param	MyRightYAxis				Right (Y) direction unit vector of Actor standing on Slope.
@param	FloorNormal					Floor Normal (unit) vector.
@param	UpVector					UpVector of reference frame.
@outparam OutSlopePitchDegreeAngle	Slope Pitch angle (degrees)
@outparam OutSlopeRollDegreeAngle		Slope Roll angle (degrees)
```

<a id="sym-1305183"></a>

## UKismetMathLibrary::LinePlaneIntersection

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4389 · prototype

```
bool UKismetMathLibrary::LinePlaneIntersection(const FVector & LineStart,const FVector & LineEnd,const FPlane & APlane,float & T,FVector & Intersection)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330438)

Комментарий исходника

```
Computes the intersection point between a line and a plane.
@param		T - The t of the intersection between the line and the plane
@param		Intersection - The point of intersection between the line and the plane
@return		True if the intersection test was successful.
```

<a id="sym-1305184"></a>

## UKismetMathLibrary::LinePlaneIntersection_OriginNormal

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4398 · prototype

```
bool UKismetMathLibrary::LinePlaneIntersection_OriginNormal(const FVector & LineStart,const FVector & LineEnd,FVector PlaneOrigin,FVector PlaneNormal,float & T,FVector & Intersection)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330439)

Комментарий исходника

```
Computes the intersection point between a line and a plane.
@param		T - The t of the intersection between the line and the plane
@param		Intersection - The point of intersection between the line and the plane
@return		True if the intersection test was successful.
```

<a id="sym-1305185"></a>

## UKismetMathLibrary::WeightedMovingAverage_Float

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4410 · prototype

```
float UKismetMathLibrary::WeightedMovingAverage_Float(float CurrentSample,float PreviousSample,float Weight)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330446)

Комментарий исходника

```
Calculates the new value in a weighted moving average series using the previous value and the weight

@param CurrentSample - The value to blend with the previous sample to get a new weighted value
@param PreviousSample - The last value from the series
@param Weight - The weight to blend with

@return the next value in the series
```

<a id="sym-1305186"></a>

## UKismetMathLibrary::WeightedMovingAverage_FVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4422 · prototype

```
FVector UKismetMathLibrary::WeightedMovingAverage_FVector(FVector CurrentSample,FVector PreviousSample,float Weight)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330447)

Комментарий исходника

```
Calculates the new value in a weighted moving average series using the previous value and the weight

@param CurrentSample - The value to blend with the previous sample to get a new weighted value
@param PreviousSample - The last value from the series
@param Weight - The weight to blend with

@return the next value in the series
```

<a id="sym-1305187"></a>

## UKismetMathLibrary::WeightedMovingAverage_FRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4434 · prototype

```
FRotator UKismetMathLibrary::WeightedMovingAverage_FRotator(FRotator CurrentSample,FRotator PreviousSample,float Weight)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330448)

Комментарий исходника

```
Calculates the new value in a weighted moving average series using the previous value and the weight

@param CurrentSample - The value to blend with the previous sample to get a new weighted value
@param PreviousSample - The last value from the series
@param Weight - The weight to blend with

@return the next value in the series
```

<a id="sym-1305188"></a>

## UKismetMathLibrary::DynamicWeightedMovingAverage_Float

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4450 · prototype

```
float UKismetMathLibrary::DynamicWeightedMovingAverage_Float(float CurrentSample,float PreviousSample,float MaxDistance,float MinWeight,float MaxWeight)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330449)

Комментарий исходника

```
Calculates the new value in a weighted moving average series using the previous value and a weight range.
The weight range is used to dynamically adjust based upon distance between the samples
This allows you to smooth a value more aggressively for small noise and let large movements be smoothed less (or vice versa)

@param CurrentSample - The value to blend with the previous sample to get a new weighted value
@param PreviousSample - The last value from the series
@param MaxDistance - Distance to use as the blend between min weight or max weight
@param MinWeight - The weight use when the distance is small
@param MaxWeight - The weight use when the distance is large

@return the next value in the series
```

<a id="sym-1305189"></a>

## UKismetMathLibrary::DynamicWeightedMovingAverage_FVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4466 · prototype

```
FVector UKismetMathLibrary::DynamicWeightedMovingAverage_FVector(FVector CurrentSample,FVector PreviousSample,float MaxDistance,float MinWeight,float MaxWeight)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330450)

Комментарий исходника

```
Calculates the new value in a weighted moving average series using the previous value and a weight range.
The weight range is used to dynamically adjust based upon distance between the samples
This allows you to smooth a value more aggressively for small noise and let large movements be smoothed less (or vice versa)

@param CurrentSample - The value to blend with the previous sample to get a new weighted value
@param PreviousSample - The last value from the series
@param MaxDistance - Distance to use as the blend between min weight or max weight
@param MinWeight - The weight use when the distance is small
@param MaxWeight - The weight use when the distance is large

@return the next value in the series
```

<a id="sym-1305190"></a>

## UKismetMathLibrary::DynamicWeightedMovingAverage_FRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4482 · prototype

```
FRotator UKismetMathLibrary::DynamicWeightedMovingAverage_FRotator(FRotator CurrentSample,FRotator PreviousSample,float MaxDistance,float MinWeight,float MaxWeight)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330451)

Комментарий исходника

```
Calculates the new value in a weighted moving average series using the previous value and a weight range.
The weight range is used to dynamically adjust based upon distance between the samples
This allows you to smooth a value more aggressively for small noise and let large movements be smoothed less (or vice versa)

@param CurrentSample - The value to blend with the previous sample to get a new weighted value
@param PreviousSample - The last value from the series
@param MaxDistance - Distance to use as the blend between min weight or max weight
@param MinWeight - The weight use when the distance is small
@param MaxWeight - The weight use when the distance is large

@return the next value in the series
```

<a id="sym-1305191"></a>

## UKismetMathLibrary::Convert1DTo2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4498 · prototype

```
FIntPoint UKismetMathLibrary::Convert1DTo2D(int32 Index1D,int32 XSize)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330452)

Комментарий исходника

```
Maps a 1D array index to a 2D array index.

@param Index1D - The 1D array index
@param XSize - X dimension of the 2D array

@return The equivalent 2D index of the array
```

<a id="sym-1305192"></a>

## UKismetMathLibrary::Convert1DTo3D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4511 · prototype

```
FIntVector UKismetMathLibrary::Convert1DTo3D(int32 Index1D,int32 XSize,int32 YSize)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330453)

Комментарий исходника

```
Maps a 1D array index to a 3D array index.

@param Index1D - The 1D array index
@param XSize - X dimension of the 3D array
@param YSize - Y dimension of the 3D array

@return The equivalent 3D index of the array
```

<a id="sym-1305193"></a>

## UKismetMathLibrary::Convert2DTo1D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4523 · prototype

```
int32 UKismetMathLibrary::Convert2DTo1D(const FIntPoint & Index2D,int32 XSize)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330454)

Комментарий исходника

```
Maps a 2D array index to a 1D array index.

@param Index2D - The 2D array index
@param XSize - X dimension of the 2D array

@return The equivalent 1D index of the array
```

<a id="sym-1305194"></a>

## UKismetMathLibrary::Convert3DTo1D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4536 · prototype

```
int32 UKismetMathLibrary::Convert3DTo1D(const FIntVector & Index3D,int32 XSize,int32 YSize)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330455)

Комментарий исходника

```
Maps a 3D array index to a 1D array index.

@param Index3D - The 3D array index
@param XSize - X dimension of the 3D array
@param YSize - Y dimension of the 3D array

@return The equivalent 1D index of the array
```

<a id="sym-1305195"></a>

## UKismetMathLibrary::MakeVector_NetQuantize

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4540 · function

```
FVector_NetQuantize UKismetMathLibrary::MakeVector_NetQuantize(double X,double Y,double Z)
```

Возвращает результат FVector_NetQuantize с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4540–4540

```
4540 Возвращает FVector_NetQuantize(X, Y, Z)
```

<a id="sym-1305196"></a>

## UKismetMathLibrary::MakeVector_NetQuantize10

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4542 · function

```
FVector_NetQuantize10 UKismetMathLibrary::MakeVector_NetQuantize10(double X,double Y,double Z)
```

Возвращает результат FVector_NetQuantize10 с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4542–4542

```
4542 Возвращает FVector_NetQuantize10(X, Y, Z)
```

<a id="sym-1305197"></a>

## UKismetMathLibrary::MakeVector_NetQuantize100

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4544 · function

```
FVector_NetQuantize100 UKismetMathLibrary::MakeVector_NetQuantize100(double X,double Y,double Z)
```

Возвращает результат FVector_NetQuantize100 с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4544–4544

```
4544 Возвращает FVector_NetQuantize100(X, Y, Z)
```

<a id="sym-1305198"></a>

## UKismetMathLibrary::MakeVector_NetQuantizeNormal

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4546 · function

```
FVector_NetQuantizeNormal UKismetMathLibrary::MakeVector_NetQuantizeNormal(double X,double Y,double Z)
```

Возвращает результат FVector_NetQuantizeNormal с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4546–4546

```
4546 Возвращает FVector_NetQuantizeNormal(X, Y, Z)
```

<a id="sym-1305199"></a>

## UKismetMathLibrary::BreakVector_NetQuantize

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4548 · function

```
void UKismetMathLibrary::BreakVector_NetQuantize(FVector_NetQuantize InVec,double & X,double & Y,double & Z)
```

AST · строки 4548–4548

```
4548 Вызывает BreakVector((FVector)InVec, X, Y, Z)
```

<a id="sym-1305200"></a>

## UKismetMathLibrary::BreakVector_NetQuantize10

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4550 · function

```
void UKismetMathLibrary::BreakVector_NetQuantize10(FVector_NetQuantize10 InVec,double & X,double & Y,double & Z)
```

AST · строки 4550–4550

```
4550 Вызывает BreakVector((FVector)InVec, X, Y, Z)
```

<a id="sym-1305201"></a>

## UKismetMathLibrary::BreakVector_NetQuantize100

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4552 · function

```
void UKismetMathLibrary::BreakVector_NetQuantize100(FVector_NetQuantize100 InVec,double & X,double & Y,double & Z)
```

AST · строки 4552–4552

```
4552 Вызывает BreakVector((FVector)InVec, X, Y, Z)
```

<a id="sym-1305202"></a>

## UKismetMathLibrary::BreakVector_NetQuantizeNormal

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4554 · function

```
void UKismetMathLibrary::BreakVector_NetQuantizeNormal(FVector_NetQuantizeNormal InVec,double & X,double & Y,double & Z)
```

AST · строки 4554–4554

```
4554 Вызывает BreakVector((FVector)InVec, X, Y, Z)
```

<a id="sym-1305203"></a>

## UKismetMathLibrary::ReportError_Divide_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4558 · prototype

```
void UKismetMathLibrary::ReportError_Divide_ByteByte()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330302)

<a id="sym-1305204"></a>

## UKismetMathLibrary::ReportError_Percent_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4559 · prototype

```
void UKismetMathLibrary::ReportError_Percent_ByteByte()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330303)

<a id="sym-1305205"></a>

## UKismetMathLibrary::ReportError_Divide_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4560 · prototype

```
void UKismetMathLibrary::ReportError_Divide_IntInt()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330304)

<a id="sym-1305206"></a>

## UKismetMathLibrary::ReportError_Divide_FloatFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4561 · prototype

```
void UKismetMathLibrary::ReportError_Divide_FloatFloat()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330306)

<a id="sym-1305207"></a>

## UKismetMathLibrary::ReportError_Divide_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4562 · prototype

```
void UKismetMathLibrary::ReportError_Divide_DoubleDouble()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330305)

<a id="sym-1305208"></a>

## UKismetMathLibrary::ReportError_Divide_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4563 · prototype

```
void UKismetMathLibrary::ReportError_Divide_Int64Int64()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330307)

<a id="sym-1305209"></a>

## UKismetMathLibrary::ReportError_Percent_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4564 · prototype

```
void UKismetMathLibrary::ReportError_Percent_IntInt()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330308)

<a id="sym-1305210"></a>

## UKismetMathLibrary::ReportError_Percent_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4565 · prototype

```
void UKismetMathLibrary::ReportError_Percent_Int64Int64()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330309)

<a id="sym-1305211"></a>

## UKismetMathLibrary::ReportError_Sqrt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4566 · prototype

```
void UKismetMathLibrary::ReportError_Sqrt()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330310)

<a id="sym-1305212"></a>

## UKismetMathLibrary::ReportError_Divide_VectorFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4567 · prototype

```
void UKismetMathLibrary::ReportError_Divide_VectorFloat()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330311)

<a id="sym-1305213"></a>

## UKismetMathLibrary::ReportError_Divide_VectorInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4568 · prototype

```
void UKismetMathLibrary::ReportError_Divide_VectorInt()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330312)

<a id="sym-1305214"></a>

## UKismetMathLibrary::ReportError_Divide_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4569 · prototype

```
void UKismetMathLibrary::ReportError_Divide_VectorVector()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330313)

<a id="sym-1305215"></a>

## UKismetMathLibrary::ReportError_ProjectVectorOnToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4570 · prototype

```
void UKismetMathLibrary::ReportError_ProjectVectorOnToVector()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330315)

<a id="sym-1305216"></a>

## UKismetMathLibrary::ReportError_Divide_IntPointOnInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4571 · prototype

```
void UKismetMathLibrary::ReportError_Divide_IntPointOnInt()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330317)

<a id="sym-1305217"></a>

## UKismetMathLibrary::ReportError_Divide_IntPointOnIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4572 · prototype

```
void UKismetMathLibrary::ReportError_Divide_IntPointOnIntPoint()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330318)

<a id="sym-1305218"></a>

## UKismetMathLibrary::ReportError_Divide_Vector2DFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4573 · prototype

```
void UKismetMathLibrary::ReportError_Divide_Vector2DFloat()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330316)

<a id="sym-1305219"></a>

## UKismetMathLibrary::ReportError_Divide_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4574 · prototype

```
void UKismetMathLibrary::ReportError_Divide_Vector2DVector2D()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330314)

<a id="sym-1305220"></a>

## UKismetMathLibrary::ReportError_DaysInMonth

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.h, строка 4575 · prototype

```
void UKismetMathLibrary::ReportError_DaysInMonth()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330319)

<a id="sym-1305221"></a>

## UKismetMathLibrary::RandomBool

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 14 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::RandomBool()
```

Возвращает результат FMath::RandBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FMath::RandBool()
```

<a id="sym-1305222"></a>

## UKismetMathLibrary::Not_PreBool

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 20 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Not_PreBool(bool A)
```

Возвращает результат применения оператора ! к A.

AST · строки 20–23

```
22 Возвращает !A
```

<a id="sym-1305223"></a>

## UKismetMathLibrary::EqualEqual_BoolBool

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 26 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_BoolBool(bool A,bool B)
```

AST · строки 26–29

```
28 Возвращает ((!A) == (!B))
```

<a id="sym-1305224"></a>

## UKismetMathLibrary::NotEqual_BoolBool

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 32 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_BoolBool(bool A,bool B)
```

AST · строки 32–35

```
34 Возвращает ((!A) != (!B))
```

<a id="sym-1305225"></a>

## UKismetMathLibrary::BooleanAND

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 38 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::BooleanAND(bool A,bool B)
```

AST · строки 38–41

```
40 Возвращает A && B
```

<a id="sym-1305226"></a>

## UKismetMathLibrary::BooleanNAND

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 44 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::BooleanNAND(bool A,bool B)
```

AST · строки 44–47

```
46 Возвращает !(A && B)
```

<a id="sym-1305227"></a>

## UKismetMathLibrary::BooleanOR

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 50 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::BooleanOR(bool A,bool B)
```

AST · строки 50–53

```
52 Возвращает A || B
```

<a id="sym-1305228"></a>

## UKismetMathLibrary::BooleanXOR

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 56 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::BooleanXOR(bool A,bool B)
```

AST · строки 56–59

```
58 Возвращает A ^ B
```

<a id="sym-1305229"></a>

## UKismetMathLibrary::BooleanNOR

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 62 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::BooleanNOR(bool A,bool B)
```

AST · строки 62–65

```
64 Возвращает !(A || B)
```

<a id="sym-1305230"></a>

## UKismetMathLibrary::Multiply_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 68 · function

```
KISMET_MATH_INLINE uint8 UKismetMathLibrary::Multiply_ByteByte(uint8 A,uint8 B)
```

AST · строки 68–71

```
70 Возвращает A * B
```

<a id="sym-1305231"></a>

## UKismetMathLibrary::Add_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 74 · function

```
KISMET_MATH_INLINE uint8 UKismetMathLibrary::Add_ByteByte(uint8 A,uint8 B)
```

AST · строки 74–77

```
76 Возвращает A + B
```

<a id="sym-1305232"></a>

## UKismetMathLibrary::Subtract_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 80 · function

```
KISMET_MATH_INLINE uint8 UKismetMathLibrary::Subtract_ByteByte(uint8 A,uint8 B)
```

AST · строки 80–83

```
82 Возвращает A - B
```

<a id="sym-1305233"></a>

## UKismetMathLibrary::Divide_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 86 · function

```
KISMET_MATH_INLINE uint8 UKismetMathLibrary::Divide_ByteByte(uint8 A,uint8 B)
```

AST · строки 86–95

```
88 Если (B == 0)
90   Вызывает ReportError_Divide_ByteByte()
91   Возвращает 0
94 Возвращает (A / B)
```

<a id="sym-1305234"></a>

## UKismetMathLibrary::Percent_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 98 · function

```
KISMET_MATH_INLINE uint8 UKismetMathLibrary::Percent_ByteByte(uint8 A,uint8 B)
```

AST · строки 98–107

```
100 Если (B == 0)
102   Вызывает ReportError_Percent_ByteByte()
103   Возвращает 0
106 Возвращает (A % B)
```

<a id="sym-1305235"></a>

## UKismetMathLibrary::BMin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 110 · function

```
KISMET_MATH_INLINE uint8 UKismetMathLibrary::BMin(uint8 A,uint8 B)
```

AST · строки 110–113

```
112 Возвращает FMath::Min<uint8>(A, B)
```

<a id="sym-1305236"></a>

## UKismetMathLibrary::BMax

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 116 · function

```
KISMET_MATH_INLINE uint8 UKismetMathLibrary::BMax(uint8 A,uint8 B)
```

AST · строки 116–119

```
118 Возвращает FMath::Max<uint8>(A, B)
```

<a id="sym-1305237"></a>

## UKismetMathLibrary::Less_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 122 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Less_ByteByte(uint8 A,uint8 B)
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 122–125

```
124 Возвращает A < B
```

<a id="sym-1305238"></a>

## UKismetMathLibrary::Greater_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 128 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Greater_ByteByte(uint8 A,uint8 B)
```

Результат определяет оператор > для левого операнда A и правого операнда B.

AST · строки 128–131

```
130 Возвращает A > B
```

<a id="sym-1305239"></a>

## UKismetMathLibrary::LessEqual_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 134 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::LessEqual_ByteByte(uint8 A,uint8 B)
```

Результат определяет оператор <= для левого операнда A и правого операнда B.

AST · строки 134–137

```
136 Возвращает A <= B
```

<a id="sym-1305240"></a>

## UKismetMathLibrary::GreaterEqual_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 140 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::GreaterEqual_ByteByte(uint8 A,uint8 B)
```

Результат определяет оператор >= для левого операнда A и правого операнда B.

AST · строки 140–143

```
142 Возвращает A >= B
```

<a id="sym-1305241"></a>

## UKismetMathLibrary::EqualEqual_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 146 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_ByteByte(uint8 A,uint8 B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 146–149

```
148 Возвращает A == B
```

<a id="sym-1305242"></a>

## UKismetMathLibrary::NotEqual_ByteByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 152 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_ByteByte(uint8 A,uint8 B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 152–155

```
154 Возвращает A != B
```

<a id="sym-1305243"></a>

## UKismetMathLibrary::Multiply_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 158 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Multiply_IntInt(int32 A,int32 B)
```

AST · строки 158–161

```
160 Возвращает A * B
```

<a id="sym-1305244"></a>

## UKismetMathLibrary::Add_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 164 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Add_IntInt(int32 A,int32 B)
```

AST · строки 164–167

```
166 Возвращает A + B
```

<a id="sym-1305245"></a>

## UKismetMathLibrary::Subtract_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 170 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Subtract_IntInt(int32 A,int32 B)
```

AST · строки 170–173

```
172 Возвращает A - B
```

<a id="sym-1305246"></a>

## UKismetMathLibrary::Less_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 176 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Less_IntInt(int32 A,int32 B)
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 176–179

```
178 Возвращает A < B
```

<a id="sym-1305247"></a>

## UKismetMathLibrary::Greater_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 182 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Greater_IntInt(int32 A,int32 B)
```

Результат определяет оператор > для левого операнда A и правого операнда B.

AST · строки 182–185

```
184 Возвращает A > B
```

<a id="sym-1305248"></a>

## UKismetMathLibrary::LessEqual_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 188 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::LessEqual_IntInt(int32 A,int32 B)
```

Результат определяет оператор <= для левого операнда A и правого операнда B.

AST · строки 188–191

```
190 Возвращает A <= B
```

<a id="sym-1305249"></a>

## UKismetMathLibrary::GreaterEqual_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 194 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::GreaterEqual_IntInt(int32 A,int32 B)
```

Результат определяет оператор >= для левого операнда A и правого операнда B.

AST · строки 194–197

```
196 Возвращает A >= B
```

<a id="sym-1305250"></a>

## UKismetMathLibrary::EqualEqual_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 200 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_IntInt(int32 A,int32 B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 200–203

```
202 Возвращает A == B
```

<a id="sym-1305251"></a>

## UKismetMathLibrary::NotEqual_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 206 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_IntInt(int32 A,int32 B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 206–209

```
208 Возвращает A != B
```

<a id="sym-1305252"></a>

## UKismetMathLibrary::And_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 212 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::And_IntInt(int32 A,int32 B)
```

AST · строки 212–215

```
214 Возвращает A & B
```

<a id="sym-1305253"></a>

## UKismetMathLibrary::Xor_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 218 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Xor_IntInt(int32 A,int32 B)
```

AST · строки 218–221

```
220 Возвращает A ^ B
```

<a id="sym-1305254"></a>

## UKismetMathLibrary::Or_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 224 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Or_IntInt(int32 A,int32 B)
```

AST · строки 224–227

```
226 Возвращает A | B
```

<a id="sym-1305255"></a>

## UKismetMathLibrary::Not_Int

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 230 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Not_Int(int32 A)
```

AST · строки 230–233

```
232 Возвращает ~A
```

<a id="sym-1305256"></a>

## UKismetMathLibrary::SignOfInteger

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 236 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::SignOfInteger(int32 A)
```

AST · строки 236–239

```
238 Возвращает FMath::Sign<int32>(A)
```

<a id="sym-1305257"></a>

## UKismetMathLibrary::RandomInteger

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 242 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::RandomInteger(int32 A)
```

Возвращает результат FMath::RandHelper с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает FMath::RandHelper(A)
```

<a id="sym-1305258"></a>

## UKismetMathLibrary::RandomIntegerInRange

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 248 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::RandomIntegerInRange(int32 Min,int32 Max)
```

Возвращает результат FMath::RandRange с аргументами Min, Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает FMath::RandRange(Min, Max)
```

<a id="sym-1305259"></a>

## UKismetMathLibrary::Min

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 254 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Min(int32 A,int32 B)
```

Возвращает результат FMath::Min с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает FMath::Min(A, B)
```

<a id="sym-1305260"></a>

## UKismetMathLibrary::Max

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 260 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Max(int32 A,int32 B)
```

Возвращает результат FMath::Max с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает FMath::Max(A, B)
```

<a id="sym-1305261"></a>

## UKismetMathLibrary::Clamp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 266 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Clamp(int32 V,int32 A,int32 B)
```

Возвращает результат FMath::Clamp с аргументами V, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает FMath::Clamp(V, A, B)
```

<a id="sym-1305262"></a>

## UKismetMathLibrary::Wrap

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 272 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Wrap(int32 Value,int32 Min,int32 Max)
```

AST · строки 272–276

```
275 Возвращает (int32)FMath::Wrap((double)Value, (double)Min, (double)Max)
```

<a id="sym-1305263"></a>

## UKismetMathLibrary::Abs_Int

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 279 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Abs_Int(int32 A)
```

Возвращает результат FMath::Abs с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает FMath::Abs(A)
```

<a id="sym-1305264"></a>

## UKismetMathLibrary::Multiply_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 285 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::Multiply_Int64Int64(int64 A,int64 B)
```

AST · строки 285–288

```
287 Возвращает A * B
```

<a id="sym-1305265"></a>

## UKismetMathLibrary::Add_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 291 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::Add_Int64Int64(int64 A,int64 B)
```

AST · строки 291–294

```
293 Возвращает A + B
```

<a id="sym-1305266"></a>

## UKismetMathLibrary::Subtract_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 297 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::Subtract_Int64Int64(int64 A,int64 B)
```

AST · строки 297–300

```
299 Возвращает A - B
```

<a id="sym-1305267"></a>

## UKismetMathLibrary::Less_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 303 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Less_Int64Int64(int64 A,int64 B)
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 303–306

```
305 Возвращает A < B
```

<a id="sym-1305268"></a>

## UKismetMathLibrary::Greater_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 309 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Greater_Int64Int64(int64 A,int64 B)
```

Результат определяет оператор > для левого операнда A и правого операнда B.

AST · строки 309–312

```
311 Возвращает A > B
```

<a id="sym-1305269"></a>

## UKismetMathLibrary::LessEqual_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 315 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::LessEqual_Int64Int64(int64 A,int64 B)
```

Результат определяет оператор <= для левого операнда A и правого операнда B.

AST · строки 315–318

```
317 Возвращает A <= B
```

<a id="sym-1305270"></a>

## UKismetMathLibrary::GreaterEqual_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 321 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::GreaterEqual_Int64Int64(int64 A,int64 B)
```

Результат определяет оператор >= для левого операнда A и правого операнда B.

AST · строки 321–324

```
323 Возвращает A >= B
```

<a id="sym-1305271"></a>

## UKismetMathLibrary::EqualEqual_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 327 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_Int64Int64(int64 A,int64 B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 327–330

```
329 Возвращает A == B
```

<a id="sym-1305272"></a>

## UKismetMathLibrary::NotEqual_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 333 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_Int64Int64(int64 A,int64 B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 333–336

```
335 Возвращает A != B
```

<a id="sym-1305273"></a>

## UKismetMathLibrary::And_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 339 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::And_Int64Int64(int64 A,int64 B)
```

AST · строки 339–342

```
341 Возвращает A & B
```

<a id="sym-1305274"></a>

## UKismetMathLibrary::Xor_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 345 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::Xor_Int64Int64(int64 A,int64 B)
```

AST · строки 345–348

```
347 Возвращает A ^ B
```

<a id="sym-1305275"></a>

## UKismetMathLibrary::Or_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 351 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::Or_Int64Int64(int64 A,int64 B)
```

AST · строки 351–354

```
353 Возвращает A | B
```

<a id="sym-1305276"></a>

## UKismetMathLibrary::Not_Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 357 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::Not_Int64(int64 A)
```

AST · строки 357–360

```
359 Возвращает ~A
```

<a id="sym-1305277"></a>

## UKismetMathLibrary::SignOfInteger64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 363 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::SignOfInteger64(int64 A)
```

AST · строки 363–366

```
365 Возвращает FMath::Sign<int64>(A)
```

<a id="sym-1305278"></a>

## UKismetMathLibrary::RandomInteger64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 369 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::RandomInteger64(int64 A)
```

Возвращает результат FMath::RandHelper64 с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает FMath::RandHelper64(A)
```

<a id="sym-1305279"></a>

## UKismetMathLibrary::RandomInteger64InRange

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 375 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::RandomInteger64InRange(int64 Min,int64 Max)
```

Возвращает результат FMath::RandRange с аргументами Min, Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает FMath::RandRange(Min, Max)
```

<a id="sym-1305280"></a>

## UKismetMathLibrary::MinInt64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 381 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::MinInt64(int64 A,int64 B)
```

Возвращает результат FMath::Min с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает FMath::Min(A, B)
```

<a id="sym-1305281"></a>

## UKismetMathLibrary::MaxInt64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 387 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::MaxInt64(int64 A,int64 B)
```

Возвращает результат FMath::Max с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает FMath::Max(A, B)
```

<a id="sym-1305282"></a>

## UKismetMathLibrary::ClampInt64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 393 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::ClampInt64(int64 V,int64 A,int64 B)
```

Возвращает результат FMath::Clamp с аргументами V, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает FMath::Clamp(V, A, B)
```

<a id="sym-1305283"></a>

## UKismetMathLibrary::Abs_Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 399 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::Abs_Int64(int64 A)
```

Возвращает результат FMath::Abs с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает FMath::Abs(A)
```

<a id="sym-1305284"></a>

## UKismetMathLibrary::MultiplyMultiply_FloatFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 405 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::MultiplyMultiply_FloatFloat(double Base,double Exp)
```

Возвращает результат FMath::Pow с аргументами Base, Exp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает FMath::Pow(Base, Exp)
```

<a id="sym-1305285"></a>

## UKismetMathLibrary::Multiply_IntFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 411 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Multiply_IntFloat(int32 A,double B)
```

AST · строки 411–414

```
413 Возвращает A * B
```

<a id="sym-1305286"></a>

## UKismetMathLibrary::Divide_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 417 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Divide_IntInt(int32 A,int32 B)
```

AST · строки 417–426

```
419 Если (B == 0)
421   Вызывает ReportError_Divide_IntInt()
422   Возвращает 0
425 Возвращает (A / B)
```

<a id="sym-1305287"></a>

## UKismetMathLibrary::Divide_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 429 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::Divide_Int64Int64(int64 A,int64 B)
```

AST · строки 429–438

```
431 Если (B == 0)
433   Вызывает ReportError_Divide_Int64Int64()
434   Возвращает 0
437 Возвращает (A / B)
```

<a id="sym-1305288"></a>

## UKismetMathLibrary::Percent_IntInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 442 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Percent_IntInt(int32 A,int32 B)
```

AST · строки 442–451

```
444 Если (B == 0)
446   Вызывает ReportError_Percent_IntInt()
447   Возвращает 0
450 Возвращает (A % B)
```

<a id="sym-1305289"></a>

## UKismetMathLibrary::Percent_Int64Int64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 454 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::Percent_Int64Int64(int64 A,int64 B)
```

AST · строки 454–463

```
456 Если (B == 0)
458   Вызывает ReportError_Percent_Int64Int64()
459   Возвращает 0
462 Возвращает (A % B)
```

<a id="sym-1305290"></a>

## UKismetMathLibrary::Fraction

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 466 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Fraction(double A)
```

Возвращает результат FMath::Fractional с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–469

```
468 Возвращает FMath::Fractional(A)
```

<a id="sym-1305291"></a>

## UKismetMathLibrary::Add_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 472 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Add_DoubleDouble(double A,double B)
```

AST · строки 472–475

```
474 Возвращает A + B
```

<a id="sym-1305292"></a>

## UKismetMathLibrary::Subtract_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 478 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Subtract_DoubleDouble(double A,double B)
```

AST · строки 478–481

```
480 Возвращает A - B
```

<a id="sym-1305293"></a>

## UKismetMathLibrary::Multiply_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 484 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Multiply_DoubleDouble(double A,double B)
```

AST · строки 484–487

```
486 Возвращает A * B
```

<a id="sym-1305294"></a>

## UKismetMathLibrary::Divide_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 490 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Divide_DoubleDouble(double A,double B)
```

AST · строки 490–498

```
492 Если (B == 0.0)
494   Вызывает ReportError_Divide_DoubleDouble()
495   Возвращает 0.0
497 Возвращает A / B
```

<a id="sym-1305295"></a>

## UKismetMathLibrary::Less_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 501 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Less_DoubleDouble(double A,double B)
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 501–504

```
503 Возвращает A < B
```

<a id="sym-1305296"></a>

## UKismetMathLibrary::Greater_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 507 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Greater_DoubleDouble(double A,double B)
```

Результат определяет оператор > для левого операнда A и правого операнда B.

AST · строки 507–510

```
509 Возвращает A > B
```

<a id="sym-1305297"></a>

## UKismetMathLibrary::LessEqual_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 513 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::LessEqual_DoubleDouble(double A,double B)
```

Результат определяет оператор <= для левого операнда A и правого операнда B.

AST · строки 513–516

```
515 Возвращает A <= B
```

<a id="sym-1305298"></a>

## UKismetMathLibrary::GreaterEqual_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 519 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::GreaterEqual_DoubleDouble(double A,double B)
```

Результат определяет оператор >= для левого операнда A и правого операнда B.

AST · строки 519–522

```
521 Возвращает A >= B
```

<a id="sym-1305299"></a>

## UKismetMathLibrary::EqualEqual_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 525 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_DoubleDouble(double A,double B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 525–528

```
527 Возвращает A == B
```

<a id="sym-1305300"></a>

## UKismetMathLibrary::NearlyEqual_FloatFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 531 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NearlyEqual_FloatFloat(double A,double B,double ErrorTolerance)
```

Возвращает результат FMath::IsNearlyEqual с аргументами A, B, ErrorTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–534

```
533 Возвращает FMath::IsNearlyEqual(A, B, ErrorTolerance)
```

<a id="sym-1305301"></a>

## UKismetMathLibrary::NotEqual_DoubleDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 537 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_DoubleDouble(double A,double B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 537–540

```
539 Возвращает A != B
```

<a id="sym-1305302"></a>

## UKismetMathLibrary::GridSnap_Float

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 543 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::GridSnap_Float(double Location,double GridSize)
```

Возвращает результат FMath::GridSnap с аргументами Location, GridSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–546

```
545 Возвращает FMath::GridSnap(Location, GridSize)
```

<a id="sym-1305303"></a>

## UKismetMathLibrary::GetPI

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 549 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::GetPI()
```

AST · строки 549–552

```
551 Возвращает UE_DOUBLE_PI
```

<a id="sym-1305304"></a>

## UKismetMathLibrary::GetTAU

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 555 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::GetTAU()
```

AST · строки 555–558

```
557 Возвращает 2.0 * UE_DOUBLE_PI
```

<a id="sym-1305305"></a>

## UKismetMathLibrary::DegreesToRadians

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 561 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::DegreesToRadians(double A)
```

Возвращает результат FMath::DegreesToRadians с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–564

```
563 Возвращает FMath::DegreesToRadians(A)
```

<a id="sym-1305306"></a>

## UKismetMathLibrary::RadiansToDegrees

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 567 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::RadiansToDegrees(double A)
```

Возвращает результат FMath::RadiansToDegrees с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает FMath::RadiansToDegrees(A)
```

<a id="sym-1305307"></a>

## UKismetMathLibrary::Abs

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 573 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Abs(double A)
```

Возвращает результат FMath::Abs с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–576

```
575 Возвращает FMath::Abs(A)
```

<a id="sym-1305308"></a>

## UKismetMathLibrary::Sin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 579 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Sin(double A)
```

Возвращает результат FMath::Sin с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–582

```
581 Возвращает FMath::Sin(A)
```

<a id="sym-1305309"></a>

## UKismetMathLibrary::Asin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 585 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Asin(double A)
```

Возвращает результат FMath::Asin с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–588

```
587 Возвращает FMath::Asin(A)
```

<a id="sym-1305310"></a>

## UKismetMathLibrary::Cos

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 591 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Cos(double A)
```

Возвращает результат FMath::Cos с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–594

```
593 Возвращает FMath::Cos(A)
```

<a id="sym-1305311"></a>

## UKismetMathLibrary::Acos

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 597 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Acos(double A)
```

Возвращает результат FMath::Acos с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает FMath::Acos(A)
```

<a id="sym-1305312"></a>

## UKismetMathLibrary::Tan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 603 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Tan(double A)
```

Возвращает результат FMath::Tan с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–606

```
605 Возвращает FMath::Tan(A)
```

<a id="sym-1305313"></a>

## UKismetMathLibrary::Atan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 609 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Atan(double A)
```

Возвращает результат FMath::Atan с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 609–612

```
611 Возвращает FMath::Atan(A)
```

<a id="sym-1305314"></a>

## UKismetMathLibrary::Atan2

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 615 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Atan2(double Y,double X)
```

Возвращает результат FMath::Atan2 с аргументами Y, X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–618

```
617 Возвращает FMath::Atan2(Y, X)
```

<a id="sym-1305315"></a>

## UKismetMathLibrary::DegSin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 621 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::DegSin(double A)
```

AST · строки 621–624

```
623 Возвращает FMath::Sin(UE_DOUBLE_PI/(180.0) * A)
```

<a id="sym-1305316"></a>

## UKismetMathLibrary::DegAsin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 627 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::DegAsin(double A)
```

AST · строки 627–630

```
629 Возвращает (180.0)/UE_DOUBLE_PI * FMath::Asin(A)
```

<a id="sym-1305317"></a>

## UKismetMathLibrary::DegCos

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 633 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::DegCos(double A)
```

AST · строки 633–636

```
635 Возвращает FMath::Cos(UE_DOUBLE_PI/(180.0) * A)
```

<a id="sym-1305318"></a>

## UKismetMathLibrary::DegAcos

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 639 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::DegAcos(double A)
```

AST · строки 639–642

```
641 Возвращает (180.0)/UE_DOUBLE_PI * FMath::Acos(A)
```

<a id="sym-1305319"></a>

## UKismetMathLibrary::DegTan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 645 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::DegTan(double A)
```

AST · строки 645–648

```
647 Возвращает FMath::Tan(UE_DOUBLE_PI/(180.0) * A)
```

<a id="sym-1305320"></a>

## UKismetMathLibrary::DegAtan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 651 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::DegAtan(double A)
```

AST · строки 651–654

```
653 Возвращает (180.0)/UE_DOUBLE_PI * FMath::Atan(A)
```

<a id="sym-1305321"></a>

## UKismetMathLibrary::DegAtan2

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 657 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::DegAtan2(double Y,double X)
```

AST · строки 657–660

```
659 Возвращает (180.0)/UE_DOUBLE_PI * FMath::Atan2(Y, X)
```

<a id="sym-1305322"></a>

## UKismetMathLibrary::ClampAngle

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 663 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::ClampAngle(double AngleDegrees,double MinAngleDegrees,double MaxAngleDegrees)
```

Возвращает результат FMath::ClampAngle с аргументами AngleDegrees, MinAngleDegrees, MaxAngleDegrees. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–666

```
665 Возвращает FMath::ClampAngle(AngleDegrees, MinAngleDegrees, MaxAngleDegrees)
```

<a id="sym-1305323"></a>

## UKismetMathLibrary::Exp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 669 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Exp(double A)
```

Возвращает результат FMath::Exp с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–672

```
671 Возвращает FMath::Exp(A)
```

<a id="sym-1305324"></a>

## UKismetMathLibrary::Loge

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 675 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Loge(double A)
```

Возвращает результат FMath::Loge с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–678

```
677 Возвращает FMath::Loge(A)
```

<a id="sym-1305325"></a>

## UKismetMathLibrary::Sqrt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 681 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Sqrt(double A)
```

AST · строки 681–692

```
683 Если (A >= 0.0)
685   Возвращает FMath::Sqrt(A)
687 Иначе
689   Вызывает ReportError_Sqrt()
690   Возвращает 0.0
```

<a id="sym-1305326"></a>

## UKismetMathLibrary::Square

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 695 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Square(double A)
```

Возвращает результат FMath::Square с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 695–698

```
697 Возвращает FMath::Square(A)
```

<a id="sym-1305327"></a>

## UKismetMathLibrary::Round

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 701 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Round(double A)
```

AST · строки 701–704

```
703 Возвращает static_cast<int32>(FMath::RoundToInt(A))
```

<a id="sym-1305328"></a>

## UKismetMathLibrary::FFloor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 707 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::FFloor(double A)
```

AST · строки 707–710

```
709 Возвращает static_cast<int32>(FMath::FloorToInt(A))
```

<a id="sym-1305329"></a>

## UKismetMathLibrary::FTrunc

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 713 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::FTrunc(double A)
```

AST · строки 713–716

```
715 Возвращает static_cast<int32>(FMath::TruncToInt(A))
```

<a id="sym-1305330"></a>

## UKismetMathLibrary::Round64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 719 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::Round64(double A)
```

AST · строки 719–722

```
721 Возвращает (int64)FMath::RoundToDouble(A)
```

<a id="sym-1305331"></a>

## UKismetMathLibrary::FFloor64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 725 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::FFloor64(double A)
```

AST · строки 725–728

```
727 Возвращает (int64)FMath::FloorToDouble(A)
```

<a id="sym-1305332"></a>

## UKismetMathLibrary::FTrunc64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 731 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::FTrunc64(double A)
```

AST · строки 731–734

```
733 Возвращает (int64)A
```

<a id="sym-1305333"></a>

## UKismetMathLibrary::FCeil64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 737 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::FCeil64(double A)
```

AST · строки 737–740

```
739 Возвращает (int64)FMath::CeilToDouble(A)
```

<a id="sym-1305334"></a>

## UKismetMathLibrary::FCeil

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 743 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::FCeil(double A)
```

AST · строки 743–746

```
745 Возвращает static_cast<int32>(FMath::CeilToInt(A))
```

<a id="sym-1305335"></a>

## UKismetMathLibrary::SignOfFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 749 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::SignOfFloat(double A)
```

AST · строки 749–752

```
751 Возвращает FMath::Sign<double>(A)
```

<a id="sym-1305336"></a>

## UKismetMathLibrary::MultiplyByPi

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 755 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::MultiplyByPi(double Value)
```

AST · строки 755–758

```
757 Возвращает Value * UE_DOUBLE_PI
```

<a id="sym-1305337"></a>

## UKismetMathLibrary::FixedTurn

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 761 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::FixedTurn(float InCurrent,float InDesired,float InDeltaRate)
```

Возвращает результат FMath::FixedTurn с аргументами InCurrent, InDesired, InDeltaRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 761–764

```
763 Возвращает FMath::FixedTurn(InCurrent, InDesired, InDeltaRate)
```

<a id="sym-1305338"></a>

## UKismetMathLibrary::RandomFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 767 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::RandomFloat()
```

Возвращает результат FMath::FRand без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает FMath::FRand()
```

<a id="sym-1305339"></a>

## UKismetMathLibrary::RandomFloatInRange

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 773 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::RandomFloatInRange(double Min,double Max)
```

Возвращает результат FMath::FRandRange с аргументами Min, Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–776

```
775 Возвращает FMath::FRandRange(Min, Max)
```

<a id="sym-1305340"></a>

## UKismetMathLibrary::FMin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 779 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::FMin(double A,double B)
```

Возвращает результат FMath::Min с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–782

```
781 Возвращает FMath::Min(A, B)
```

<a id="sym-1305341"></a>

## UKismetMathLibrary::FMax

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 785 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::FMax(double A,double B)
```

Возвращает результат FMath::Max с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 785–788

```
787 Возвращает FMath::Max(A, B)
```

<a id="sym-1305342"></a>

## UKismetMathLibrary::FClamp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 791 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::FClamp(double V,double A,double B)
```

Возвращает результат FMath::Clamp с аргументами V, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 791–794

```
793 Возвращает FMath::Clamp(V, A, B)
```

<a id="sym-1305343"></a>

## UKismetMathLibrary::FWrap

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 797 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::FWrap(double Value,double Min,double Max)
```

Возвращает результат FMath::Wrap с аргументами Value, Min, Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 797–800

```
799 Возвращает FMath::Wrap(Value, Min, Max)
```

<a id="sym-1305344"></a>

## UKismetMathLibrary::Lerp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 803 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Lerp(double A,double B,double V)
```

AST · строки 803–806

```
805 Возвращает A + V*(B-A)
```

<a id="sym-1305345"></a>

## UKismetMathLibrary::FInterpTo

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 809 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::FInterpTo(double Current,double Target,double DeltaTime,double InterpSpeed)
```

Возвращает результат FMath::FInterpTo с аргументами Current, Target, DeltaTime, InterpSpeed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–812

```
811 Возвращает FMath::FInterpTo(Current, Target, DeltaTime, InterpSpeed)
```

<a id="sym-1305346"></a>

## UKismetMathLibrary::FInterpTo_Constant

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 815 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::FInterpTo_Constant(double Current,double Target,double DeltaTime,double InterpSpeed)
```

Возвращает результат FMath::FInterpConstantTo с аргументами Current, Target, DeltaTime, InterpSpeed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 815–818

```
817 Возвращает FMath::FInterpConstantTo(Current, Target, DeltaTime, InterpSpeed)
```

<a id="sym-1305347"></a>

## UKismetMathLibrary::RInterpTo_Constant

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 825 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::RInterpTo_Constant(FRotator Current,FRotator Target,float DeltaTime,float InterpSpeed)
```

Возвращает результат FMath::RInterpConstantTo с аргументами Current, Target, DeltaTime, InterpSpeed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 825–828

```
827 Возвращает FMath::RInterpConstantTo(Current, Target, DeltaTime, InterpSpeed)
```

<a id="sym-1305348"></a>

## UKismetMathLibrary::EqualEqual_RotatorRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 832 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_RotatorRotator(FRotator A,FRotator B,float ErrorTolerance)
```

Возвращает результат A.Equals с аргументами B, ErrorTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–835

```
834 Возвращает A.Equals(B, ErrorTolerance)
```

<a id="sym-1305349"></a>

## UKismetMathLibrary::NotEqual_RotatorRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 838 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_RotatorRotator(FRotator A,FRotator B,float ErrorTolerance)
```

AST · строки 838–841

```
840 Возвращает !A.Equals(B, ErrorTolerance)
```

<a id="sym-1305350"></a>

## UKismetMathLibrary::Multiply_RotatorFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 844 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::Multiply_RotatorFloat(FRotator A,float B)
```

AST · строки 844–847

```
846 Возвращает A * B
```

<a id="sym-1305351"></a>

## UKismetMathLibrary::Multiply_RotatorInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 850 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::Multiply_RotatorInt(FRotator A,int32 B)
```

AST · строки 850–853

```
852 Возвращает A * (float)B
```

<a id="sym-1305352"></a>

## UKismetMathLibrary::NegateRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 856 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::NegateRotator(FRotator A)
```

Возвращает результат A.GetInverse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–859

```
858 Возвращает A.GetInverse()
```

<a id="sym-1305353"></a>

## UKismetMathLibrary::RInterpTo

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 862 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::RInterpTo(FRotator Current,FRotator Target,float DeltaTime,float InterpSpeed)
```

Возвращает результат FMath::RInterpTo с аргументами Current, Target, DeltaTime, InterpSpeed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–865

```
864 Возвращает FMath::RInterpTo(Current, Target, DeltaTime, InterpSpeed)
```

<a id="sym-1305354"></a>

## UKismetMathLibrary::MakeTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 872 · function

```
KISMET_MATH_INLINE FTransform UKismetMathLibrary::MakeTransform(FVector Translation,FRotator Rotation,FVector Scale)
```

Возвращает результат FTransform с аргументами Rotation, Translation, Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 872–875

```
874 Возвращает FTransform(Rotation, Translation, Scale)
```

<a id="sym-1305355"></a>

## UKismetMathLibrary::BreakTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 878 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::BreakTransform(const FTransform & InTransform,FVector & Translation,FRotator & Rotation,FVector & Scale)
```

AST · строки 878–883

```
880 Записывает в Translation значение InTransform.GetLocation()
881 Записывает в Rotation значение InTransform.Rotator()
882 Записывает в Scale значение InTransform.GetScale3D()
```

<a id="sym-1305356"></a>

## UKismetMathLibrary::TransformLocation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 886 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::TransformLocation(const FTransform & T,FVector Location)
```

Возвращает результат T.TransformPosition с аргументами Location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–889

```
888 Возвращает T.TransformPosition(Location)
```

<a id="sym-1305357"></a>

## UKismetMathLibrary::TransformDirection

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 892 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::TransformDirection(const FTransform & T,FVector Direction)
```

Возвращает результат T.TransformVectorNoScale с аргументами Direction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 892–895

```
894 Возвращает T.TransformVectorNoScale(Direction)
```

<a id="sym-1305358"></a>

## UKismetMathLibrary::InverseTransformLocation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 898 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::InverseTransformLocation(const FTransform & T,FVector Location)
```

Возвращает результат T.InverseTransformPosition с аргументами Location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–901

```
900 Возвращает T.InverseTransformPosition(Location)
```

<a id="sym-1305359"></a>

## UKismetMathLibrary::InverseTransformDirection

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 904 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::InverseTransformDirection(const FTransform & T,FVector Direction)
```

Возвращает результат T.InverseTransformVectorNoScale с аргументами Direction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 904–907

```
906 Возвращает T.InverseTransformVectorNoScale(Direction)
```

<a id="sym-1305360"></a>

## UKismetMathLibrary::ComposeTransforms

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 910 · function

```
KISMET_MATH_INLINE FTransform UKismetMathLibrary::ComposeTransforms(const FTransform & A,const FTransform & B)
```

AST · строки 910–913

```
912 Возвращает A * B
```

<a id="sym-1305361"></a>

## UKismetMathLibrary::MakeRelativeTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 916 · function

```
KISMET_MATH_INLINE FTransform UKismetMathLibrary::MakeRelativeTransform(const FTransform & A,const FTransform & RelativeTo)
```

Возвращает результат A.GetRelativeTransform с аргументами RelativeTo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 916–919

```
918 Возвращает A.GetRelativeTransform(RelativeTo)
```

<a id="sym-1305362"></a>

## UKismetMathLibrary::InvertTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 922 · function

```
KISMET_MATH_INLINE FTransform UKismetMathLibrary::InvertTransform(const FTransform & T)
```

Возвращает результат T.Inverse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 922–925

```
924 Возвращает T.Inverse()
```

<a id="sym-1305363"></a>

## UKismetMathLibrary::EqualEqual_TransformTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 928 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_TransformTransform(const FTransform & A,const FTransform & B)
```

Возвращает результат NearlyEqual_TransformTransform с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–931

```
930 Возвращает NearlyEqual_TransformTransform(A, B)
```

<a id="sym-1305364"></a>

## UKismetMathLibrary::IntPoint_Zero

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 938 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::IntPoint_Zero()
```

AST · строки 938–941

```
940 Возвращает FIntPoint::ZeroValue
```

<a id="sym-1305365"></a>

## UKismetMathLibrary::IntPoint_One

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 944 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::IntPoint_One()
```

Возвращает результат FIntPoint с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 944–947

```
946 Возвращает FIntPoint(1)
```

<a id="sym-1305366"></a>

## UKismetMathLibrary::IntPoint_Up

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 950 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::IntPoint_Up()
```

Возвращает результат FIntPoint с аргументами 0, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 950–953

```
952 Возвращает FIntPoint(0, -1)
```

<a id="sym-1305367"></a>

## UKismetMathLibrary::IntPoint_Left

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 956 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::IntPoint_Left()
```

Возвращает результат FIntPoint с аргументами -1, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 956–959

```
958 Возвращает FIntPoint(-1, 0)
```

<a id="sym-1305368"></a>

## UKismetMathLibrary::IntPoint_Right

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 962 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::IntPoint_Right()
```

Возвращает результат FIntPoint с аргументами 1, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 962–965

```
964 Возвращает FIntPoint(1, 0)
```

<a id="sym-1305369"></a>

## UKismetMathLibrary::IntPoint_Down

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 968 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::IntPoint_Down()
```

Возвращает результат FIntPoint с аргументами 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–971

```
970 Возвращает FIntPoint(0, 1)
```

<a id="sym-1305370"></a>

## UKismetMathLibrary::Conv_IntPointToVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 974 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Conv_IntPointToVector2D(FIntPoint InIntPoint)
```

Возвращает результат FVector2D с аргументами InIntPoint.X, InIntPoint.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–977

```
976 Возвращает FVector2D(InIntPoint.X, InIntPoint.Y)
```

<a id="sym-1305371"></a>

## UKismetMathLibrary::Add_IntPointIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 981 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::Add_IntPointIntPoint(FIntPoint A,FIntPoint B)
```

AST · строки 981–984

```
983 Возвращает A + B
```

<a id="sym-1305372"></a>

## UKismetMathLibrary::Add_IntPointInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 987 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::Add_IntPointInt(FIntPoint A,int32 B)
```

AST · строки 987–990

```
989 Возвращает A + FIntPoint(B)
```

<a id="sym-1305373"></a>

## UKismetMathLibrary::Subtract_IntPointIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 993 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::Subtract_IntPointIntPoint(FIntPoint A,FIntPoint B)
```

AST · строки 993–996

```
995 Возвращает A - B
```

<a id="sym-1305374"></a>

## UKismetMathLibrary::Subtract_IntPointInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 999 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::Subtract_IntPointInt(FIntPoint A,int32 B)
```

AST · строки 999–1002

```
1001 Возвращает A - FIntPoint(B)
```

<a id="sym-1305375"></a>

## UKismetMathLibrary::Multiply_IntPointIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1005 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::Multiply_IntPointIntPoint(FIntPoint A,FIntPoint B)
```

AST · строки 1005–1008

```
1007 Возвращает A * B
```

<a id="sym-1305376"></a>

## UKismetMathLibrary::Multiply_IntPointInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1011 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::Multiply_IntPointInt(FIntPoint A,int32 B)
```

AST · строки 1011–1014

```
1013 Возвращает A * FIntPoint(B)
```

<a id="sym-1305377"></a>

## UKismetMathLibrary::Divide_IntPointIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1017 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::Divide_IntPointIntPoint(FIntPoint A,FIntPoint B)
```

AST · строки 1017–1025

```
1019 Если (B.X == 0 || B.Y == 0)
1021   Вызывает ReportError_Divide_IntPointOnIntPoint()
1022   Возвращает FIntPoint::ZeroValue
1024 Возвращает A / B
```

<a id="sym-1305378"></a>

## UKismetMathLibrary::Divide_IntPointInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1028 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::Divide_IntPointInt(FIntPoint A,int32 B)
```

AST · строки 1028–1037

```
1030 Если (B == 0)
1032   Вызывает ReportError_Divide_IntPointOnInt()
1033   Возвращает FIntPoint::ZeroValue
1036 Возвращает A / FIntPoint(B)
```

<a id="sym-1305379"></a>

## UKismetMathLibrary::Equal_IntPointIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1040 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Equal_IntPointIntPoint(FIntPoint A,FIntPoint B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1040–1043

```
1042 Возвращает A == B
```

<a id="sym-1305380"></a>

## UKismetMathLibrary::NotEqual_IntPointIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1046 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_IntPointIntPoint(FIntPoint A,FIntPoint B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 1046–1049

```
1048 Возвращает A != B
```

<a id="sym-1305381"></a>

## UKismetMathLibrary::Vector2D_One

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1056 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Vector2D_One()
```

AST · строки 1056–1059

```
1058 Возвращает FVector2D::UnitVector
```

<a id="sym-1305382"></a>

## UKismetMathLibrary::Vector2D_Unit45Deg

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1062 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Vector2D_Unit45Deg()
```

AST · строки 1062–1065

```
1064 Возвращает FVector2D::Unit45Deg
```

<a id="sym-1305383"></a>

## UKismetMathLibrary::Vector2D_Zero

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1068 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Vector2D_Zero()
```

AST · строки 1068–1071

```
1070 Возвращает FVector2D::ZeroVector
```

<a id="sym-1305384"></a>

## UKismetMathLibrary::MakeVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1074 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::MakeVector2D(double X,double Y)
```

Возвращает результат FVector2D с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1074–1077

```
1076 Возвращает FVector2D(X, Y)
```

<a id="sym-1305385"></a>

## UKismetMathLibrary::BreakVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1080 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::BreakVector2D(FVector2D InVec,double & X,double & Y)
```

AST · строки 1080–1084

```
1082 Записывает в X значение InVec.X
1083 Записывает в Y значение InVec.Y
```

<a id="sym-1305386"></a>

## UKismetMathLibrary::Conv_Vector2DToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1087 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Conv_Vector2DToVector(FVector2D InVec2D,float Z)
```

Возвращает результат FVector с аргументами InVec2D, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1087–1090

```
1089 Возвращает FVector(InVec2D, Z)
```

<a id="sym-1305387"></a>

## UKismetMathLibrary::Conv_Vector2DToIntPoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1093 · function

```
KISMET_MATH_INLINE FIntPoint UKismetMathLibrary::Conv_Vector2DToIntPoint(FVector2D InVec2D)
```

Возвращает результат InVec2D.IntPoint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1093–1096

```
1095 Возвращает InVec2D.IntPoint()
```

<a id="sym-1305388"></a>

## UKismetMathLibrary::Add_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1099 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Add_Vector2DVector2D(FVector2D A,FVector2D B)
```

AST · строки 1099–1102

```
1101 Возвращает A + B
```

<a id="sym-1305389"></a>

## UKismetMathLibrary::Subtract_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1105 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Subtract_Vector2DVector2D(FVector2D A,FVector2D B)
```

AST · строки 1105–1108

```
1107 Возвращает A - B
```

<a id="sym-1305390"></a>

## UKismetMathLibrary::Multiply_Vector2DFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1111 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Multiply_Vector2DFloat(FVector2D A,double B)
```

AST · строки 1111–1114

```
1113 Возвращает A * B
```

<a id="sym-1305391"></a>

## UKismetMathLibrary::Multiply_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1117 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Multiply_Vector2DVector2D(FVector2D A,FVector2D B)
```

AST · строки 1117–1120

```
1119 Возвращает A * B
```

<a id="sym-1305392"></a>

## UKismetMathLibrary::Divide_Vector2DFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1123 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Divide_Vector2DFloat(FVector2D A,double B)
```

AST · строки 1123–1132

```
1125 Если (B == 0.f)
1127   Вызывает ReportError_Divide_Vector2DFloat()
1128   Возвращает FVector2D::ZeroVector
1131 Возвращает A / B
```

<a id="sym-1305393"></a>

## UKismetMathLibrary::Divide_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1135 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Divide_Vector2DVector2D(FVector2D A,FVector2D B)
```

AST · строки 1135–1144

```
1137 Если (B.X == 0.f || B.Y == 0.f)
1139   Вызывает ReportError_Divide_Vector2DVector2D()
1140   Возвращает FVector2D::ZeroVector
1143 Возвращает A / B
```

<a id="sym-1305394"></a>

## UKismetMathLibrary::Add_Vector2DFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1147 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Add_Vector2DFloat(FVector2D A,double B)
```

AST · строки 1147–1150

```
1149 Возвращает A+B
```

<a id="sym-1305395"></a>

## UKismetMathLibrary::Subtract_Vector2DFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1153 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Subtract_Vector2DFloat(FVector2D A,double B)
```

AST · строки 1153–1156

```
1155 Возвращает A-B
```

<a id="sym-1305396"></a>

## UKismetMathLibrary::EqualExactly_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1159 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualExactly_Vector2DVector2D(FVector2D A,FVector2D B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1159–1162

```
1161 Возвращает A == B
```

<a id="sym-1305397"></a>

## UKismetMathLibrary::EqualEqual_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1165 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_Vector2DVector2D(FVector2D A,FVector2D B,float ErrorTolerance)
```

Возвращает результат A.Equals с аргументами B,ErrorTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1165–1168

```
1167 Возвращает A.Equals(B,ErrorTolerance)
```

<a id="sym-1305398"></a>

## UKismetMathLibrary::NotEqualExactly_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1171 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqualExactly_Vector2DVector2D(FVector2D A,FVector2D B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 1171–1174

```
1173 Возвращает A != B
```

<a id="sym-1305399"></a>

## UKismetMathLibrary::NotEqual_Vector2DVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1177 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_Vector2DVector2D(FVector2D A,FVector2D B,float ErrorTolerance)
```

AST · строки 1177–1180

```
1179 Возвращает !A.Equals(B,ErrorTolerance)
```

<a id="sym-1305400"></a>

## UKismetMathLibrary::Negated2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1183 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Negated2D(const FVector2D & A)
```

Возвращает результат FVector2D с аргументами -A.X, -A.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1183–1186

```
1185 Возвращает FVector2D(-A.X, -A.Y)
```

<a id="sym-1305401"></a>

## UKismetMathLibrary::Set2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1189 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Set2D(FVector2D & A,double X,double Y)
```

Передаёт управление A.Set с аргументами X, Y. Сам вызов записан как отдельная инструкция.

AST · строки 1189–1192

```
1191 Вызывает A.Set(X, Y)
```

<a id="sym-1305402"></a>

## UKismetMathLibrary::ClampAxes2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1195 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::ClampAxes2D(FVector2D A,double MinAxisVal,double MaxAxisVal)
```

Возвращает результат A.ClampAxes с аргументами MinAxisVal, MaxAxisVal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1195–1198

```
1197 Возвращает A.ClampAxes(MinAxisVal, MaxAxisVal)
```

<a id="sym-1305403"></a>

## UKismetMathLibrary::CrossProduct2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1201 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::CrossProduct2D(FVector2D A,FVector2D B)
```

Возвращает результат FVector2D::CrossProduct с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1201–1204

```
1203 Возвращает FVector2D::CrossProduct(A, B)
```

<a id="sym-1305404"></a>

## UKismetMathLibrary::Distance2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1207 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Distance2D(FVector2D V1,FVector2D V2)
```

Возвращает результат FVector2D::Distance с аргументами V1, V2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1207–1210

```
1209 Возвращает FVector2D::Distance(V1, V2)
```

<a id="sym-1305405"></a>

## UKismetMathLibrary::DistanceSquared2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1213 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::DistanceSquared2D(FVector2D V1,FVector2D V2)
```

Возвращает результат FVector2D::DistSquared с аргументами V1, V2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1213–1216

```
1215 Возвращает FVector2D::DistSquared(V1, V2)
```

<a id="sym-1305406"></a>

## UKismetMathLibrary::DotProduct2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1219 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::DotProduct2D(FVector2D A,FVector2D B)
```

Возвращает результат FVector2D::DotProduct с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1219–1222

```
1221 Возвращает FVector2D::DotProduct(A, B)
```

<a id="sym-1305407"></a>

## UKismetMathLibrary::GetAbs2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1225 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::GetAbs2D(FVector2D A)
```

Возвращает результат A.GetAbs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1225–1228

```
1227 Возвращает A.GetAbs()
```

<a id="sym-1305408"></a>

## UKismetMathLibrary::GetAbsMax2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1231 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::GetAbsMax2D(FVector2D A)
```

Возвращает результат A.GetAbsMax без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1231–1234

```
1233 Возвращает A.GetAbsMax()
```

<a id="sym-1305409"></a>

## UKismetMathLibrary::GetMax2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1237 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::GetMax2D(FVector2D A)
```

Возвращает результат A.GetMax без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1237–1240

```
1239 Возвращает A.GetMax()
```

<a id="sym-1305410"></a>

## UKismetMathLibrary::GetMin2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1243 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::GetMin2D(FVector2D A)
```

Возвращает результат A.GetMin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1243–1246

```
1245 Возвращает A.GetMin()
```

<a id="sym-1305411"></a>

## UKismetMathLibrary::GetRotated2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1249 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::GetRotated2D(FVector2D A,float AngleDeg)
```

Возвращает результат A.GetRotated с аргументами AngleDeg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1249–1252

```
1251 Возвращает A.GetRotated(AngleDeg)
```

<a id="sym-1305412"></a>

## UKismetMathLibrary::IsNearlyZero2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1255 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::IsNearlyZero2D(const FVector2D & A,float Tolerance)
```

Возвращает результат A.IsNearlyZero с аргументами Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1255–1258

```
1257 Возвращает A.IsNearlyZero(Tolerance)
```

<a id="sym-1305413"></a>

## UKismetMathLibrary::IsZero2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1261 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::IsZero2D(const FVector2D & A)
```

Возвращает результат A.IsZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1261–1264

```
1263 Возвращает A.IsZero()
```

<a id="sym-1305414"></a>

## UKismetMathLibrary::Vector2DInterpTo

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1267 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Vector2DInterpTo(FVector2D Current,FVector2D Target,float DeltaTime,float InterpSpeed)
```

Возвращает результат FMath::Vector2DInterpTo с аргументами Current, Target, DeltaTime, InterpSpeed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1267–1270

```
1269 Возвращает FMath::Vector2DInterpTo(Current, Target, DeltaTime, InterpSpeed)
```

<a id="sym-1305415"></a>

## UKismetMathLibrary::Vector2DInterpTo_Constant

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1273 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Vector2DInterpTo_Constant(FVector2D Current,FVector2D Target,float DeltaTime,float InterpSpeed)
```

Возвращает результат FMath::Vector2DInterpConstantTo с аргументами Current, Target, DeltaTime, InterpSpeed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1273–1276

```
1275 Возвращает FMath::Vector2DInterpConstantTo(Current, Target, DeltaTime, InterpSpeed)
```

<a id="sym-1305416"></a>

## UKismetMathLibrary::Normal2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1279 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Normal2D(FVector2D A)
```

Возвращает результат A.GetSafeNormal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1279–1282

```
1281 Возвращает A.GetSafeNormal()
```

<a id="sym-1305417"></a>

## UKismetMathLibrary::NormalSafe2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1285 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::NormalSafe2D(FVector2D A,float Tolerance)
```

Возвращает результат A.GetSafeNormal с аргументами Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1285–1288

```
1287 Возвращает A.GetSafeNormal(Tolerance)
```

<a id="sym-1305418"></a>

## UKismetMathLibrary::Normalize2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1291 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Normalize2D(FVector2D & A,float Tolerance)
```

Передаёт управление A.Normalize с аргументами Tolerance. Сам вызов записан как отдельная инструкция.

AST · строки 1291–1294

```
1293 Вызывает A.Normalize(Tolerance)
```

<a id="sym-1305419"></a>

## UKismetMathLibrary::Spherical2DToUnitCartesian

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1297 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Spherical2DToUnitCartesian(FVector2D A)
```

Возвращает результат A.SphericalToUnitCartesian без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1297–1300

```
1299 Возвращает A.SphericalToUnitCartesian()
```

<a id="sym-1305420"></a>

## UKismetMathLibrary::ToDirectionAndLength2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1303 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::ToDirectionAndLength2D(FVector2D A,FVector2D & OutDir,double & OutLength)
```

Передаёт управление A.ToDirectionAndLength с аргументами OutDir, OutLength. Сам вызов записан как отдельная инструкция.

AST · строки 1303–1306

```
1305 Вызывает A.ToDirectionAndLength(OutDir, OutLength)
```

<a id="sym-1305421"></a>

## UKismetMathLibrary::ToRounded2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1309 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::ToRounded2D(FVector2D A)
```

Возвращает результат A.RoundToVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1309–1312

```
1311 Возвращает A.RoundToVector()
```

<a id="sym-1305422"></a>

## UKismetMathLibrary::ToSign2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1315 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::ToSign2D(FVector2D A)
```

Возвращает результат A.GetSignVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1315–1318

```
1317 Возвращает A.GetSignVector()
```

<a id="sym-1305423"></a>

## UKismetMathLibrary::VSize2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1321 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::VSize2D(FVector2D A)
```

Возвращает результат A.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1321–1324

```
1323 Возвращает A.Size()
```

<a id="sym-1305424"></a>

## UKismetMathLibrary::VSize2DSquared

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1327 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::VSize2DSquared(FVector2D A)
```

Возвращает результат A.SizeSquared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1327–1330

```
1329 Возвращает A.SizeSquared()
```

<a id="sym-1305425"></a>

## UKismetMathLibrary::Vector_Zero

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1337 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_Zero()
```

AST · строки 1337–1340

```
1339 Возвращает FVector::ZeroVector
```

<a id="sym-1305426"></a>

## UKismetMathLibrary::Vector_One

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1343 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_One()
```

AST · строки 1343–1346

```
1345 Возвращает FVector::OneVector
```

<a id="sym-1305427"></a>

## UKismetMathLibrary::Vector_Forward

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1349 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_Forward()
```

AST · строки 1349–1352

```
1351 Возвращает FVector::ForwardVector
```

<a id="sym-1305428"></a>

## UKismetMathLibrary::Vector_Backward

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1355 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_Backward()
```

AST · строки 1355–1358

```
1357 Возвращает FVector::BackwardVector
```

<a id="sym-1305429"></a>

## UKismetMathLibrary::Vector_Up

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1361 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_Up()
```

AST · строки 1361–1364

```
1363 Возвращает FVector::UpVector
```

<a id="sym-1305430"></a>

## UKismetMathLibrary::Vector_Down

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1367 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_Down()
```

AST · строки 1367–1370

```
1369 Возвращает FVector::DownVector
```

<a id="sym-1305431"></a>

## UKismetMathLibrary::Vector_Right

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1373 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_Right()
```

AST · строки 1373–1376

```
1375 Возвращает FVector::RightVector
```

<a id="sym-1305432"></a>

## UKismetMathLibrary::Vector_Left

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1379 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_Left()
```

AST · строки 1379–1382

```
1381 Возвращает FVector::LeftVector
```

<a id="sym-1305433"></a>

## UKismetMathLibrary::MakeVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1385 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::MakeVector(double X,double Y,double Z)
```

Возвращает результат FVector с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1385–1388

```
1387 Возвращает FVector(X, Y, Z)
```

<a id="sym-1305434"></a>

## UKismetMathLibrary::Vector_Assign

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1391 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Vector_Assign(FVector & A,const FVector & InVector)
```

Выполняет присваивание A из InVector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1391–1394

```
1393 Записывает в A значение InVector
```

<a id="sym-1305435"></a>

## UKismetMathLibrary::Vector_Set

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1397 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Vector_Set(FVector & A,double X,double Y,double Z)
```

Передаёт управление A.Set с аргументами X, Y, Z. Сам вызов записан как отдельная инструкция.

AST · строки 1397–1400

```
1399 Вызывает A.Set(X, Y, Z)
```

<a id="sym-1305436"></a>

## UKismetMathLibrary::BreakVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1403 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::BreakVector(FVector InVec,double & X,double & Y,double & Z)
```

AST · строки 1403–1408

```
1405 Записывает в X значение InVec.X
1406 Записывает в Y значение InVec.Y
1407 Записывает в Z значение InVec.Z
```

<a id="sym-1305437"></a>

## UKismetMathLibrary::Conv_VectorToRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1411 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::Conv_VectorToRotator(FVector InVec)
```

Возвращает результат InVec.ToOrientationRotator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1411–1414

```
1413 Возвращает InVec.ToOrientationRotator()
```

<a id="sym-1305438"></a>

## UKismetMathLibrary::Conv_VectorToQuaternion

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1417 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Conv_VectorToQuaternion(FVector InVec)
```

Возвращает результат InVec.ToOrientationQuat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1417–1420

```
1419 Возвращает InVec.ToOrientationQuat()
```

<a id="sym-1305439"></a>

## UKismetMathLibrary::Vector_SlerpVectorToDirection

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1423 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_SlerpVectorToDirection(FVector Vector,FVector Direction,double Alpha)
```

Возвращает результат FVector::SlerpVectorToDirection с аргументами Vector, Direction, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1423–1426

```
1425 Возвращает FVector::SlerpVectorToDirection(Vector, Direction, Alpha)
```

<a id="sym-1305440"></a>

## UKismetMathLibrary::Vector_SlerpNormals

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1429 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_SlerpNormals(FVector NormalA,FVector NormalB,double Alpha)
```

Возвращает результат FVector::SlerpNormals с аргументами NormalA, NormalB, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1429–1432

```
1431 Возвращает FVector::SlerpNormals(NormalA, NormalB, Alpha)
```

<a id="sym-1305441"></a>

## UKismetMathLibrary::Conv_VectorToLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1435 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::Conv_VectorToLinearColor(FVector InVec)
```

Возвращает результат FLinearColor с аргументами InVec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1435–1438

```
1437 Возвращает FLinearColor(InVec)
```

<a id="sym-1305442"></a>

## UKismetMathLibrary::Conv_VectorToVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1441 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Conv_VectorToVector2D(FVector InVec)
```

Возвращает результат FVector2D с аргументами InVec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1441–1444

```
1443 Возвращает FVector2D(InVec)
```

<a id="sym-1305443"></a>

## UKismetMathLibrary::Conv_VectorToTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1447 · function

```
KISMET_MATH_INLINE FTransform UKismetMathLibrary::Conv_VectorToTransform(FVector InTranslation)
```

Возвращает результат FTransform с аргументами InTranslation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1447–1450

```
1449 Возвращает FTransform(InTranslation)
```

<a id="sym-1305444"></a>

## UKismetMathLibrary::Multiply_VectorFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1453 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Multiply_VectorFloat(FVector A,double B)
```

AST · строки 1453–1456

```
1455 Возвращает A * B
```

<a id="sym-1305445"></a>

## UKismetMathLibrary::Multiply_VectorInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1459 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Multiply_VectorInt(FVector A,int32 B)
```

AST · строки 1459–1462

```
1461 Возвращает A * (float)B
```

<a id="sym-1305446"></a>

## UKismetMathLibrary::Multiply_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1465 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Multiply_VectorVector(FVector A,FVector B)
```

AST · строки 1465–1468

```
1467 Возвращает A * B
```

<a id="sym-1305447"></a>

## UKismetMathLibrary::Divide_VectorFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1471 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Divide_VectorFloat(FVector A,double B)
```

AST · строки 1471–1480

```
1473 Если (B == 0.f)
1475   Вызывает ReportError_Divide_VectorFloat()
1476   Возвращает FVector::ZeroVector
1479 Возвращает A / B
```

<a id="sym-1305448"></a>

## UKismetMathLibrary::Divide_VectorInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1483 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Divide_VectorInt(FVector A,int32 B)
```

AST · строки 1483–1492

```
1485 Если (B == 0)
1487   Вызывает ReportError_Divide_VectorInt()
1488   Возвращает FVector::ZeroVector
1491 Возвращает A / (float)B
```

<a id="sym-1305449"></a>

## UKismetMathLibrary::Divide_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1495 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Divide_VectorVector(FVector A,FVector B)
```

AST · строки 1495–1504

```
1497 Если (B.X == 0.f || B.Y == 0.f || B.Z == 0.f)
1499   Вызывает ReportError_Divide_VectorVector()
1500   Возвращает FVector::ZeroVector
1503 Возвращает A / B
```

<a id="sym-1305450"></a>

## UKismetMathLibrary::Add_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1507 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Add_VectorVector(FVector A,FVector B)
```

AST · строки 1507–1510

```
1509 Возвращает A + B
```

<a id="sym-1305451"></a>

## UKismetMathLibrary::Add_VectorFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1513 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Add_VectorFloat(FVector A,double B)
```

AST · строки 1513–1516

```
1515 Возвращает A + B
```

<a id="sym-1305452"></a>

## UKismetMathLibrary::Add_VectorInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1519 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Add_VectorInt(FVector A,int32 B)
```

AST · строки 1519–1522

```
1521 Возвращает A + (float)B
```

<a id="sym-1305453"></a>

## UKismetMathLibrary::Subtract_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1525 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Subtract_VectorVector(FVector A,FVector B)
```

AST · строки 1525–1528

```
1527 Возвращает A - B
```

<a id="sym-1305454"></a>

## UKismetMathLibrary::Subtract_VectorFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1531 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Subtract_VectorFloat(FVector A,double B)
```

AST · строки 1531–1534

```
1533 Возвращает A - B
```

<a id="sym-1305455"></a>

## UKismetMathLibrary::Subtract_VectorInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1537 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Subtract_VectorInt(FVector A,int32 B)
```

AST · строки 1537–1540

```
1539 Возвращает A - (float)B
```

<a id="sym-1305456"></a>

## UKismetMathLibrary::LessLess_VectorRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1543 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::LessLess_VectorRotator(FVector A,FRotator B)
```

Возвращает результат B.UnrotateVector с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1543–1546

```
1545 Возвращает B.UnrotateVector(A)
```

<a id="sym-1305457"></a>

## UKismetMathLibrary::GreaterGreater_VectorRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1549 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::GreaterGreater_VectorRotator(FVector A,FRotator B)
```

Возвращает результат B.RotateVector с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1549–1552

```
1551 Возвращает B.RotateVector(A)
```

<a id="sym-1305458"></a>

## UKismetMathLibrary::EqualExactly_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1555 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualExactly_VectorVector(FVector A,FVector B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1555–1558

```
1557 Возвращает A == B
```

<a id="sym-1305459"></a>

## UKismetMathLibrary::EqualEqual_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1561 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_VectorVector(FVector A,FVector B,float ErrorTolerance)
```

Возвращает результат A.Equals с аргументами B, ErrorTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1561–1564

```
1563 Возвращает A.Equals(B, ErrorTolerance)
```

<a id="sym-1305460"></a>

## UKismetMathLibrary::NotEqualExactly_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1567 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqualExactly_VectorVector(FVector A,FVector B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 1567–1570

```
1569 Возвращает A != B
```

<a id="sym-1305461"></a>

## UKismetMathLibrary::NotEqual_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1573 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_VectorVector(FVector A,FVector B,float ErrorTolerance)
```

AST · строки 1573–1576

```
1575 Возвращает !A.Equals(B, ErrorTolerance)
```

<a id="sym-1305462"></a>

## UKismetMathLibrary::Cross_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1579 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Cross_VectorVector(FVector A,FVector B)
```

Возвращает результат FVector::CrossProduct с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1579–1582

```
1581 Возвращает FVector::CrossProduct(A, B)
```

<a id="sym-1305463"></a>

## UKismetMathLibrary::Dot_VectorVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1585 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Dot_VectorVector(FVector A,FVector B)
```

Возвращает результат FVector::DotProduct с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1585–1588

```
1587 Возвращает FVector::DotProduct(A, B)
```

<a id="sym-1305464"></a>

## UKismetMathLibrary::Vector_Distance

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1591 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Vector_Distance(FVector V1,FVector V2)
```

Возвращает результат FVector::Distance с аргументами V1, V2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1591–1594

```
1593 Возвращает FVector::Distance(V1, V2)
```

<a id="sym-1305465"></a>

## UKismetMathLibrary::Vector_DistanceSquared

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1597 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Vector_DistanceSquared(FVector V1,FVector V2)
```

Возвращает результат FVector::DistSquared с аргументами V1, V2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1597–1600

```
1599 Возвращает FVector::DistSquared(V1, V2)
```

<a id="sym-1305466"></a>

## UKismetMathLibrary::Vector_Distance2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1603 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Vector_Distance2D(FVector V1,FVector V2)
```

Возвращает результат FVector::DistXY с аргументами V1, V2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1603–1606

```
1605 Возвращает FVector::DistXY(V1, V2)
```

<a id="sym-1305467"></a>

## UKismetMathLibrary::Vector_Distance2DSquared

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1609 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Vector_Distance2DSquared(FVector V1,FVector V2)
```

Возвращает результат FVector::DistSquaredXY с аргументами V1, V2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1609–1612

```
1611 Возвращает FVector::DistSquaredXY(V1, V2)
```

<a id="sym-1305468"></a>

## UKismetMathLibrary::VSize

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1615 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::VSize(FVector A)
```

Возвращает результат A.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1615–1618

```
1617 Возвращает A.Size()
```

<a id="sym-1305469"></a>

## UKismetMathLibrary::VSizeSquared

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1621 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::VSizeSquared(FVector A)
```

Возвращает результат A.SizeSquared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1621–1624

```
1623 Возвращает A.SizeSquared()
```

<a id="sym-1305470"></a>

## UKismetMathLibrary::VSizeXY

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1627 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::VSizeXY(FVector A)
```

Возвращает результат A.Size2D без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1627–1630

```
1629 Возвращает A.Size2D()
```

<a id="sym-1305471"></a>

## UKismetMathLibrary::VSizeXYSquared

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1633 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::VSizeXYSquared(FVector A)
```

Возвращает результат A.SizeSquared2D без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1633–1636

```
1635 Возвращает A.SizeSquared2D()
```

<a id="sym-1305472"></a>

## UKismetMathLibrary::Vector_IsNearlyZero

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1639 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Vector_IsNearlyZero(const FVector & A,float Tolerance)
```

Возвращает результат A.IsNearlyZero с аргументами Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1639–1642

```
1641 Возвращает A.IsNearlyZero(Tolerance)
```

<a id="sym-1305473"></a>

## UKismetMathLibrary::Vector_IsZero

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1645 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Vector_IsZero(const FVector & A)
```

AST · строки 1645–1648

```
1647 Возвращает (A.X == 0.0f) && (A.Y == 0.0f) && (A.Z == 0.0f)
```

<a id="sym-1305474"></a>

## UKismetMathLibrary::Vector_IsNAN

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1651 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Vector_IsNAN(const FVector & A)
```

Возвращает результат A.ContainsNaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1651–1654

```
1653 Возвращает A.ContainsNaN()
```

<a id="sym-1305475"></a>

## UKismetMathLibrary::Vector_IsUniform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1657 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Vector_IsUniform(const FVector & A,float Tolerance)
```

Возвращает результат A.AllComponentsEqual с аргументами Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1657–1660

```
1659 Возвращает A.AllComponentsEqual(Tolerance)
```

<a id="sym-1305476"></a>

## UKismetMathLibrary::Vector_IsUnit

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1663 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Vector_IsUnit(const FVector & A,float SquaredLenthTolerance)
```

Возвращает результат A.IsUnit с аргументами SquaredLenthTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1663–1666

```
1665 Возвращает A.IsUnit(SquaredLenthTolerance)
```

<a id="sym-1305477"></a>

## UKismetMathLibrary::Vector_IsNormal

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1669 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Vector_IsNormal(const FVector & A)
```

Возвращает результат A.IsNormalized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1669–1672

```
1671 Возвращает A.IsNormalized()
```

<a id="sym-1305478"></a>

## UKismetMathLibrary::Normal

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1675 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Normal(FVector A,float Tolerance)
```

Возвращает результат A.GetSafeNormal с аргументами Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1675–1678

```
1677 Возвращает A.GetSafeNormal(Tolerance)
```

<a id="sym-1305479"></a>

## UKismetMathLibrary::Vector_Normal2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1681 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_Normal2D(FVector A,float Tolerance)
```

Возвращает результат A.GetSafeNormal2D с аргументами Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1681–1684

```
1683 Возвращает A.GetSafeNormal2D(Tolerance)
```

<a id="sym-1305480"></a>

## UKismetMathLibrary::Vector_NormalUnsafe

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1687 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_NormalUnsafe(const FVector & A)
```

Возвращает результат A.GetUnsafeNormal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1687–1690

```
1689 Возвращает A.GetUnsafeNormal()
```

<a id="sym-1305481"></a>

## UKismetMathLibrary::Vector_Normalize

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1693 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Vector_Normalize(FVector & A,float Tolerance)
```

Передаёт управление A.Normalize с аргументами Tolerance. Сам вызов записан как отдельная инструкция.

AST · строки 1693–1696

```
1695 Вызывает A.Normalize(Tolerance)
```

<a id="sym-1305482"></a>

## UKismetMathLibrary::VLerp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1699 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::VLerp(FVector A,FVector B,float V)
```

AST · строки 1699–1702

```
1701 Возвращает A + V * (B - A)
```

<a id="sym-1305483"></a>

## UKismetMathLibrary::VInterpTo

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1705 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::VInterpTo(FVector Current,FVector Target,float DeltaTime,float InterpSpeed)
```

Возвращает результат FMath::VInterpTo с аргументами Current, Target, DeltaTime, InterpSpeed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1705–1708

```
1707 Возвращает FMath::VInterpTo(Current, Target, DeltaTime, InterpSpeed)
```

<a id="sym-1305484"></a>

## UKismetMathLibrary::VInterpTo_Constant

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1711 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::VInterpTo_Constant(FVector Current,FVector Target,float DeltaTime,float InterpSpeed)
```

Возвращает результат FMath::VInterpConstantTo с аргументами Current, Target, DeltaTime, InterpSpeed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1711–1714

```
1713 Возвращает FMath::VInterpConstantTo(Current, Target, DeltaTime, InterpSpeed)
```

<a id="sym-1305485"></a>

## UKismetMathLibrary::Vector_Reciprocal

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1717 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_Reciprocal(const FVector & A)
```

Возвращает результат A.Reciprocal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1717–1720

```
1719 Возвращает A.Reciprocal()
```

<a id="sym-1305486"></a>

## UKismetMathLibrary::RandomPointInBoundingBox

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1723 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::RandomPointInBoundingBox(const FVector Center,const FVector HalfSize)
```

AST · строки 1723–1728

```
1725 Объявляет — const FVector BoxMin = Center - HalfSize;
1726 Объявляет — const FVector BoxMax = Center + HalfSize;
1727 Возвращает FMath::RandPointInBox(FBox(BoxMin, BoxMax))
```

<a id="sym-1305487"></a>

## UKismetMathLibrary::RandomPointInBoundingBox_Box

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1731 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::RandomPointInBoundingBox_Box(const FBox Box)
```

Возвращает результат FMath::RandPointInBox с аргументами Box. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1731–1734

```
1733 Возвращает FMath::RandPointInBox(Box)
```

<a id="sym-1305488"></a>

## UKismetMathLibrary::RandomUnitVectorInConeInRadians

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1737 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::RandomUnitVectorInConeInRadians(FVector ConeDir,float ConeHalfAngleInRadians)
```

Возвращает результат FMath::VRandCone с аргументами ConeDir, ConeHalfAngleInRadians. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1737–1740

```
1739 Возвращает FMath::VRandCone(ConeDir, ConeHalfAngleInRadians)
```

<a id="sym-1305489"></a>

## UKismetMathLibrary::GetReflectionVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1743 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::GetReflectionVector(FVector Direction,FVector SurfaceNormal)
```

Возвращает результат FMath::GetReflectionVector с аргументами Direction, SurfaceNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1743–1747

```
1746 Возвращает FMath::GetReflectionVector(Direction, SurfaceNormal)
```

<a id="sym-1305490"></a>

## UKismetMathLibrary::MirrorVectorByNormal

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1750 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::MirrorVectorByNormal(FVector InVect,FVector InNormal)
```

Возвращает результат FMath::GetReflectionVector с аргументами InVect, InNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1750–1754

```
1753 Возвращает FMath::GetReflectionVector(InVect, InNormal)
```

<a id="sym-1305491"></a>

## UKismetMathLibrary::Vector_MirrorByPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1757 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_MirrorByPlane(FVector A,const FPlane & InPlane)
```

Возвращает результат A.MirrorByPlane с аргументами InPlane. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1757–1760

```
1759 Возвращает A.MirrorByPlane(InPlane)
```

<a id="sym-1305492"></a>

## UKismetMathLibrary::Vector_SnappedToGrid

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1763 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_SnappedToGrid(FVector InVect,float InGridSize)
```

Возвращает результат InVect.GridSnap с аргументами InGridSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1763–1766

```
1765 Возвращает InVect.GridSnap(InGridSize)
```

<a id="sym-1305493"></a>

## UKismetMathLibrary::Vector_BoundedToCube

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1769 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_BoundedToCube(FVector InVect,float InRadius)
```

Возвращает результат InVect.BoundToCube с аргументами InRadius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1769–1772

```
1771 Возвращает InVect.BoundToCube(InRadius)
```

<a id="sym-1305494"></a>

## UKismetMathLibrary::Vector_AddBounded

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1775 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Vector_AddBounded(FVector & A,FVector InAddVect,float InRadius)
```

Возвращает результат A.AddBounded с аргументами InAddVect, InRadius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1775–1778

```
1777 Возвращает A.AddBounded(InAddVect, InRadius)
```

<a id="sym-1305495"></a>

## UKismetMathLibrary::Vector_BoundedToBox

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1781 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_BoundedToBox(FVector InVect,FVector InBoxMin,FVector InBoxMax)
```

Возвращает результат InVect.BoundToBox с аргументами InBoxMin, InBoxMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1781–1784

```
1783 Возвращает InVect.BoundToBox(InBoxMin, InBoxMax)
```

<a id="sym-1305496"></a>

## UKismetMathLibrary::Vector_ProjectOnToNormal

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1787 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_ProjectOnToNormal(FVector V,FVector InNormal)
```

Возвращает результат V.ProjectOnToNormal с аргументами InNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1787–1790

```
1789 Возвращает V.ProjectOnToNormal(InNormal)
```

<a id="sym-1305497"></a>

## UKismetMathLibrary::ProjectVectorOnToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1793 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::ProjectVectorOnToVector(FVector V,FVector Target)
```

AST · строки 1793–1804

```
1795 Если (Target.SizeSquared() > UE_SMALL_NUMBER)
1797   Возвращает V.ProjectOnTo(Target)
1799 Иначе
1801   Вызывает ReportError_ProjectVectorOnToVector()
1802   Возвращает FVector::ZeroVector
```

<a id="sym-1305498"></a>

## UKismetMathLibrary::FindNearestPointsOnLineSegments

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1807 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::FindNearestPointsOnLineSegments(FVector Segment1Start,FVector Segment1End,FVector Segment2Start,FVector Segment2End,FVector & Segment1Point,FVector & Segment2Point)
```

Передаёт управление FMath::SegmentDistToSegmentSafe с аргументами Segment1Start, Segment1End, Segment2Start, Segment2End, Segment1Point, Segment2Point. Сам вызов записан как отдельная инструкция.

AST · строки 1807–1810

```
1809 Вызывает FMath::SegmentDistToSegmentSafe(Segment1Start, Segment1End, Segment2Start, Segment2End, Segment1Point, Segment2Point)
```

<a id="sym-1305499"></a>

## UKismetMathLibrary::FindClosestPointOnSegment

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1813 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::FindClosestPointOnSegment(FVector Point,FVector SegmentStart,FVector SegmentEnd)
```

Возвращает результат FMath::ClosestPointOnSegment с аргументами Point, SegmentStart, SegmentEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1813–1816

```
1815 Возвращает FMath::ClosestPointOnSegment(Point, SegmentStart, SegmentEnd)
```

<a id="sym-1305500"></a>

## UKismetMathLibrary::GetPointDistanceToSegment

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1819 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::GetPointDistanceToSegment(FVector Point,FVector SegmentStart,FVector SegmentEnd)
```

Возвращает результат FMath::PointDistToSegment с аргументами Point, SegmentStart, SegmentEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1819–1822

```
1821 Возвращает FMath::PointDistToSegment(Point, SegmentStart, SegmentEnd)
```

<a id="sym-1305501"></a>

## UKismetMathLibrary::GetPointDistanceToLine

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1825 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::GetPointDistanceToLine(FVector Point,FVector LineOrigin,FVector LineDirection)
```

Возвращает результат FMath::PointDistToLine с аргументами Point, LineDirection, LineOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1825–1828

```
1827 Возвращает FMath::PointDistToLine(Point, LineDirection, LineOrigin)
```

<a id="sym-1305502"></a>

## UKismetMathLibrary::ProjectPointOnToPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1831 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::ProjectPointOnToPlane(FVector Point,FVector PlaneBase,FVector PlaneNormal)
```

Возвращает результат FVector::PointPlaneProject с аргументами Point, PlaneBase, PlaneNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1831–1834

```
1833 Возвращает FVector::PointPlaneProject(Point, PlaneBase, PlaneNormal)
```

<a id="sym-1305503"></a>

## UKismetMathLibrary::ProjectVectorOnToPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1837 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::ProjectVectorOnToPlane(FVector V,FVector PlaneNormal)
```

Возвращает результат FVector::VectorPlaneProject с аргументами V, PlaneNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1837–1840

```
1839 Возвращает FVector::VectorPlaneProject(V, PlaneNormal)
```

<a id="sym-1305504"></a>

## UKismetMathLibrary::NegateVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1843 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::NegateVector(FVector A)
```

AST · строки 1843–1846

```
1845 Возвращает -A
```

<a id="sym-1305505"></a>

## UKismetMathLibrary::Vector_UnwindEuler

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1849 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Vector_UnwindEuler(FVector & A)
```

Передаёт управление A.UnwindEuler без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1849–1852

```
1851 Вызывает A.UnwindEuler()
```

<a id="sym-1305506"></a>

## UKismetMathLibrary::ClampVectorSize

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1855 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::ClampVectorSize(FVector A,double Min,double Max)
```

Возвращает результат A.GetClampedToSize с аргументами Min, Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1855–1858

```
1857 Возвращает A.GetClampedToSize(Min, Max)
```

<a id="sym-1305507"></a>

## UKismetMathLibrary::Vector_ClampSize2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1861 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_ClampSize2D(FVector A,double Min,double Max)
```

Возвращает результат A.GetClampedToSize2D с аргументами Min, Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1861–1864

```
1863 Возвращает A.GetClampedToSize2D(Min, Max)
```

<a id="sym-1305508"></a>

## UKismetMathLibrary::Vector_ClampSizeMax

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1867 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_ClampSizeMax(FVector A,double Max)
```

Возвращает результат A.GetClampedToMaxSize с аргументами Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1867–1870

```
1869 Возвращает A.GetClampedToMaxSize(Max)
```

<a id="sym-1305509"></a>

## UKismetMathLibrary::Vector_ClampSizeMax2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1873 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_ClampSizeMax2D(FVector A,double Max)
```

Возвращает результат A.GetClampedToMaxSize2D с аргументами Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1873–1876

```
1875 Возвращает A.GetClampedToMaxSize2D(Max)
```

<a id="sym-1305510"></a>

## UKismetMathLibrary::GetMinElement

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1879 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::GetMinElement(FVector A)
```

Возвращает результат A.GetMin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1879–1882

```
1881 Возвращает A.GetMin()
```

<a id="sym-1305511"></a>

## UKismetMathLibrary::GetMaxElement

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1885 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::GetMaxElement(FVector A)
```

Возвращает результат A.GetMax без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1885–1888

```
1887 Возвращает A.GetMax()
```

<a id="sym-1305512"></a>

## UKismetMathLibrary::Vector_GetAbsMax

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1891 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Vector_GetAbsMax(FVector A)
```

Возвращает результат A.GetAbsMax без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1891–1894

```
1893 Возвращает A.GetAbsMax()
```

<a id="sym-1305513"></a>

## UKismetMathLibrary::Vector_GetAbsMin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1897 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Vector_GetAbsMin(FVector A)
```

Возвращает результат A.GetAbsMin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1897–1900

```
1899 Возвращает A.GetAbsMin()
```

<a id="sym-1305514"></a>

## UKismetMathLibrary::Vector_GetAbs

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1903 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_GetAbs(FVector A)
```

Возвращает результат A.GetAbs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1903–1906

```
1905 Возвращает A.GetAbs()
```

<a id="sym-1305515"></a>

## UKismetMathLibrary::Vector_ComponentMin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1909 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_ComponentMin(FVector A,FVector B)
```

Возвращает результат A.ComponentMin с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1909–1912

```
1911 Возвращает A.ComponentMin(B)
```

<a id="sym-1305516"></a>

## UKismetMathLibrary::Vector_ComponentMax

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1915 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_ComponentMax(FVector A,FVector B)
```

Возвращает результат A.ComponentMax с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1915–1918

```
1917 Возвращает A.ComponentMax(B)
```

<a id="sym-1305517"></a>

## UKismetMathLibrary::Vector_GetSignVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1921 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_GetSignVector(FVector A)
```

Возвращает результат A.GetSignVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1921–1924

```
1923 Возвращает A.GetSignVector()
```

<a id="sym-1305518"></a>

## UKismetMathLibrary::Vector_GetProjection

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1927 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_GetProjection(FVector A)
```

Возвращает результат A.Projection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1927–1930

```
1929 Возвращает A.Projection()
```

<a id="sym-1305519"></a>

## UKismetMathLibrary::Vector_HeadingAngle

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1933 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Vector_HeadingAngle(FVector A)
```

Возвращает результат A.HeadingAngle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1933–1936

```
1935 Возвращает A.HeadingAngle()
```

<a id="sym-1305520"></a>

## UKismetMathLibrary::Vector_CosineAngle2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1939 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Vector_CosineAngle2D(FVector A,FVector B)
```

Возвращает результат A.CosineAngle2D с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1939–1942

```
1941 Возвращает A.CosineAngle2D(B)
```

<a id="sym-1305521"></a>

## UKismetMathLibrary::Vector_ToRadians

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1945 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_ToRadians(FVector A)
```

Возвращает результат FVector::DegreesToRadians с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1945–1948

```
1947 Возвращает FVector::DegreesToRadians(A)
```

<a id="sym-1305522"></a>

## UKismetMathLibrary::Vector_ToDegrees

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1951 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Vector_ToDegrees(FVector A)
```

Возвращает результат FVector::RadiansToDegrees с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1951–1954

```
1953 Возвращает FVector::RadiansToDegrees(A)
```

<a id="sym-1305523"></a>

## UKismetMathLibrary::Vector_UnitCartesianToSpherical

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1957 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Vector_UnitCartesianToSpherical(FVector A)
```

Возвращает результат A.UnitCartesianToSpherical без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1957–1960

```
1959 Возвращает A.UnitCartesianToSpherical()
```

<a id="sym-1305524"></a>

## UKismetMathLibrary::GetDirectionUnitVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1963 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::GetDirectionUnitVector(FVector From,FVector To)
```

AST · строки 1963–1966

```
1965 Возвращает (To - From).GetSafeNormal()
```

<a id="sym-1305525"></a>

## UKismetMathLibrary::FTruncVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1969 · function

```
KISMET_MATH_INLINE FIntVector UKismetMathLibrary::FTruncVector(const FVector & InVector)
```

AST · строки 1969–1974

```
1971 Возвращает FIntVector(static_cast<int32>(FMath::TruncToInt(InVector.X)), static_cast<int32>(FMath::TruncToInt(InVector.Y)), static_cast<int32>(FMath::TruncToInt(InVector.Z)))
```

<a id="sym-1305526"></a>

## UKismetMathLibrary::FTruncVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1977 · function

```
KISMET_MATH_INLINE FIntVector2 UKismetMathLibrary::FTruncVector2D(const FVector2D & InVector2D)
```

AST · строки 1977–1981

```
1979 Возвращает FIntVector2(static_cast<int32>(FMath::TruncToInt(InVector2D.X)), static_cast<int32>(FMath::TruncToInt(InVector2D.Y)))
```

<a id="sym-1305527"></a>

## UKismetMathLibrary::Vector4_Zero

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1987 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::Vector4_Zero()
```

Возвращает результат FVector4 с аргументами ForceInitToZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1987–1990

```
1989 Возвращает FVector4(ForceInitToZero)
```

<a id="sym-1305528"></a>

## UKismetMathLibrary::MakeVector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1993 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::MakeVector4(double X,double Y,double Z,double W)
```

Возвращает результат FVector4 с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1993–1996

```
1995 Возвращает FVector4(X, Y, Z, W)
```

<a id="sym-1305529"></a>

## UKismetMathLibrary::BreakVector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 1999 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::BreakVector4(const FVector4 & InVec,double & X,double & Y,double & Z,double & W)
```

AST · строки 1999–2005

```
2001 Записывает в X значение InVec.X
2002 Записывает в Y значение InVec.Y
2003 Записывает в Z значение InVec.Z
2004 Записывает в W значение InVec.W
```

<a id="sym-1305530"></a>

## UKismetMathLibrary::Conv_Vector4ToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2008 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Conv_Vector4ToVector(const FVector4 & InVector4)
```

Возвращает результат FVector с аргументами InVector4.X, InVector4.Y, InVector4.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2008–2011

```
2010 Возвращает FVector(InVector4.X, InVector4.Y, InVector4.Z)
```

<a id="sym-1305531"></a>

## UKismetMathLibrary::Conv_Vector4ToRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2014 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::Conv_Vector4ToRotator(const FVector4 & InVec)
```

Возвращает результат InVec.ToOrientationRotator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2014–2017

```
2016 Возвращает InVec.ToOrientationRotator()
```

<a id="sym-1305532"></a>

## UKismetMathLibrary::Conv_Vector4ToQuaternion

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2020 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Conv_Vector4ToQuaternion(const FVector4 & InVec)
```

Возвращает результат InVec.ToOrientationQuat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2020–2023

```
2022 Возвращает InVec.ToOrientationQuat()
```

<a id="sym-1305533"></a>

## UKismetMathLibrary::Add_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2026 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::Add_Vector4Vector4(const FVector4 & A,const FVector4 & B)
```

AST · строки 2026–2029

```
2028 Возвращает A + B
```

<a id="sym-1305534"></a>

## UKismetMathLibrary::Subtract_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2032 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::Subtract_Vector4Vector4(const FVector4 & A,const FVector4 & B)
```

AST · строки 2032–2035

```
2034 Возвращает A - B
```

<a id="sym-1305535"></a>

## UKismetMathLibrary::Multiply_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2038 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::Multiply_Vector4Vector4(const FVector4 & A,const FVector4 & B)
```

AST · строки 2038–2041

```
2040 Возвращает A * B
```

<a id="sym-1305536"></a>

## UKismetMathLibrary::Divide_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2044 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::Divide_Vector4Vector4(const FVector4 & A,const FVector4 & B)
```

AST · строки 2044–2047

```
2046 Возвращает A / B
```

<a id="sym-1305537"></a>

## UKismetMathLibrary::EqualExactly_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2050 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualExactly_Vector4Vector4(const FVector4 & A,const FVector4 & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 2050–2053

```
2052 Возвращает A == B
```

<a id="sym-1305538"></a>

## UKismetMathLibrary::EqualEqual_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2056 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_Vector4Vector4(const FVector4 & A,const FVector4 & B,float ErrorTolerance)
```

Возвращает результат A.Equals с аргументами B, ErrorTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2056–2059

```
2058 Возвращает A.Equals(B, ErrorTolerance)
```

<a id="sym-1305539"></a>

## UKismetMathLibrary::NotEqualExactly_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2062 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqualExactly_Vector4Vector4(const FVector4 & A,const FVector4 & B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 2062–2065

```
2064 Возвращает A != B
```

<a id="sym-1305540"></a>

## UKismetMathLibrary::NotEqual_Vector4Vector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2068 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_Vector4Vector4(const FVector4 & A,const FVector4 & B,float ErrorTolerance)
```

AST · строки 2068–2071

```
2070 Возвращает !A.Equals(B, ErrorTolerance)
```

<a id="sym-1305541"></a>

## UKismetMathLibrary::Vector4_Negated

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2074 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::Vector4_Negated(const FVector4 & A)
```

AST · строки 2074–2077

```
2076 Возвращает -A
```

<a id="sym-1305542"></a>

## UKismetMathLibrary::Vector4_Assign

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2080 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Vector4_Assign(FVector4 & A,const FVector4 & InVector)
```

Выполняет присваивание A из InVector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2080–2083

```
2082 Записывает в A значение InVector
```

<a id="sym-1305543"></a>

## UKismetMathLibrary::Vector4_Set

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2086 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Vector4_Set(FVector4 & A,double X,double Y,double Z,double W)
```

Передаёт управление A.Set с аргументами X, Y, Z, W. Сам вызов записан как отдельная инструкция.

AST · строки 2086–2089

```
2088 Вызывает A.Set(X, Y, Z, W)
```

<a id="sym-1305544"></a>

## UKismetMathLibrary::Vector4_CrossProduct3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2092 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::Vector4_CrossProduct3(const FVector4 & A,const FVector4 & B)
```

AST · строки 2092–2095

```
2094 Возвращает A ^ B
```

<a id="sym-1305545"></a>

## UKismetMathLibrary::Vector4_DotProduct

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2098 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Vector4_DotProduct(const FVector4 & A,const FVector4 & B)
```

Возвращает результат Dot4 с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2098–2101

```
2100 Возвращает Dot4(A, B)
```

<a id="sym-1305546"></a>

## UKismetMathLibrary::Vector4_DotProduct3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2104 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Vector4_DotProduct3(const FVector4 & A,const FVector4 & B)
```

Возвращает результат Dot3 с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2104–2107

```
2106 Возвращает Dot3(A, B)
```

<a id="sym-1305547"></a>

## UKismetMathLibrary::Vector4_IsNAN

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2110 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Vector4_IsNAN(const FVector4 & A)
```

Возвращает результат A.ContainsNaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2110–2113

```
2112 Возвращает A.ContainsNaN()
```

<a id="sym-1305548"></a>

## UKismetMathLibrary::Vector4_IsNearlyZero3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2116 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Vector4_IsNearlyZero3(const FVector4 & A,float Tolerance)
```

Возвращает результат A.IsNearlyZero3 с аргументами Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2116–2119

```
2118 Возвращает A.IsNearlyZero3(Tolerance)
```

<a id="sym-1305549"></a>

## UKismetMathLibrary::Vector4_IsZero

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2122 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Vector4_IsZero(const FVector4 & A)
```

AST · строки 2122–2125

```
2124 Возвращает (A.X == 0.0f) && (A.Y == 0.0f) && (A.Z == 0.0f) && (A.W == 0.0f)
```

<a id="sym-1305550"></a>

## UKismetMathLibrary::Vector4_Size

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2128 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Vector4_Size(const FVector4 & A)
```

Возвращает результат A.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2128–2131

```
2130 Возвращает A.Size()
```

<a id="sym-1305551"></a>

## UKismetMathLibrary::Vector4_SizeSquared

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2134 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Vector4_SizeSquared(const FVector4 & A)
```

Возвращает результат A.SizeSquared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2134–2137

```
2136 Возвращает A.SizeSquared()
```

<a id="sym-1305552"></a>

## UKismetMathLibrary::Vector4_Size3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2140 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Vector4_Size3(const FVector4 & A)
```

Возвращает результат A.Size3 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2140–2143

```
2142 Возвращает A.Size3()
```

<a id="sym-1305553"></a>

## UKismetMathLibrary::Vector4_SizeSquared3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2146 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Vector4_SizeSquared3(const FVector4 & A)
```

Возвращает результат A.SizeSquared3 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2146–2149

```
2148 Возвращает A.SizeSquared3()
```

<a id="sym-1305554"></a>

## UKismetMathLibrary::Vector4_IsUnit3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2152 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Vector4_IsUnit3(const FVector4 & A,float SquaredLenthTolerance)
```

Возвращает результат A.IsUnit3 с аргументами SquaredLenthTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2152–2155

```
2154 Возвращает A.IsUnit3(SquaredLenthTolerance)
```

<a id="sym-1305555"></a>

## UKismetMathLibrary::Vector4_IsNormal3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2158 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Vector4_IsNormal3(const FVector4 & A)
```

Возвращает результат A.IsUnit3 с аргументами UE_THRESH_VECTOR_NORMALIZED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2158–2161

```
2160 Возвращает A.IsUnit3(UE_THRESH_VECTOR_NORMALIZED)
```

<a id="sym-1305556"></a>

## UKismetMathLibrary::Vector4_Normal3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2164 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::Vector4_Normal3(const FVector4 & A,float Tolerance)
```

Возвращает результат A.GetSafeNormal с аргументами Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2164–2167

```
2166 Возвращает A.GetSafeNormal(Tolerance)
```

<a id="sym-1305557"></a>

## UKismetMathLibrary::Vector4_NormalUnsafe3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2170 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::Vector4_NormalUnsafe3(const FVector4 & A)
```

Возвращает результат A.GetUnsafeNormal3 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2170–2173

```
2172 Возвращает A.GetUnsafeNormal3()
```

<a id="sym-1305558"></a>

## UKismetMathLibrary::Vector4_Normalize3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2176 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Vector4_Normalize3(FVector4 & A,float Tolerance)
```

AST · строки 2176–2179

```
2178 Записывает в A значение A.GetSafeNormal(Tolerance)
```

<a id="sym-1305559"></a>

## UKismetMathLibrary::Vector4_MirrorByVector3

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2182 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::Vector4_MirrorByVector3(const FVector4 & Direction,const FVector4 & SurfaceNormal)
```

Возвращает результат Direction.Reflect3 с аргументами SurfaceNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2182–2185

```
2184 Возвращает Direction.Reflect3(SurfaceNormal)
```

<a id="sym-1305560"></a>

## UKismetMathLibrary::TransformVector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2188 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::TransformVector4(const FMatrix & Matrix,const FVector4 & Vec4)
```

Возвращает результат Matrix.TransformFVector4 с аргументами Vec4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2188–2191

```
2190 Возвращает Matrix.TransformFVector4(Vec4)
```

<a id="sym-1305561"></a>

## UKismetMathLibrary::EqualEqual_NameName

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2198 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_NameName(FName A,FName B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 2198–2201

```
2200 Возвращает A == B
```

<a id="sym-1305562"></a>

## UKismetMathLibrary::NotEqual_NameName

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2204 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_NameName(FName A,FName B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 2204–2207

```
2206 Возвращает A != B
```

<a id="sym-1305563"></a>

## UKismetMathLibrary::EqualEqual_ObjectObject

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2210 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_ObjectObject(class UObject * A,class UObject * B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 2210–2213

```
2212 Возвращает A == B
```

<a id="sym-1305564"></a>

## UKismetMathLibrary::NotEqual_ObjectObject

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2216 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_ObjectObject(class UObject * A,class UObject * B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 2216–2219

```
2218 Возвращает A != B
```

<a id="sym-1305565"></a>

## UKismetMathLibrary::EqualEqual_ClassClass

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2222 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_ClassClass(class UClass * A,class UClass * B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 2222–2225

```
2224 Возвращает A == B
```

<a id="sym-1305566"></a>

## UKismetMathLibrary::NotEqual_ClassClass

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2228 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_ClassClass(class UClass * A,class UClass * B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 2228–2231

```
2230 Возвращает A != B
```

<a id="sym-1305567"></a>

## UKismetMathLibrary::Add_DateTimeTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2237 · function

```
KISMET_MATH_INLINE FDateTime UKismetMathLibrary::Add_DateTimeTimespan(FDateTime A,FTimespan B)
```

AST · строки 2237–2240

```
2239 Возвращает A + B
```

<a id="sym-1305568"></a>

## UKismetMathLibrary::Subtract_DateTimeTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2243 · function

```
KISMET_MATH_INLINE FDateTime UKismetMathLibrary::Subtract_DateTimeTimespan(FDateTime A,FTimespan B)
```

AST · строки 2243–2246

```
2245 Возвращает A - B
```

<a id="sym-1305569"></a>

## UKismetMathLibrary::Subtract_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2249 · function

```
KISMET_MATH_INLINE FTimespan UKismetMathLibrary::Subtract_DateTimeDateTime(FDateTime A,FDateTime B)
```

AST · строки 2249–2252

```
2251 Возвращает A - B
```

<a id="sym-1305570"></a>

## UKismetMathLibrary::Add_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2255 · function

```
KISMET_MATH_INLINE FDateTime UKismetMathLibrary::Add_DateTimeDateTime(FDateTime A,FDateTime B)
```

AST · строки 2255–2258

```
2257 Возвращает A + FTimespan(B.GetTicks())
```

<a id="sym-1305571"></a>

## UKismetMathLibrary::EqualEqual_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2261 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_DateTimeDateTime(FDateTime A,FDateTime B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 2261–2264

```
2263 Возвращает A == B
```

<a id="sym-1305572"></a>

## UKismetMathLibrary::NotEqual_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2267 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_DateTimeDateTime(FDateTime A,FDateTime B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 2267–2270

```
2269 Возвращает A != B
```

<a id="sym-1305573"></a>

## UKismetMathLibrary::Greater_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2273 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Greater_DateTimeDateTime(FDateTime A,FDateTime B)
```

Результат определяет оператор > для левого операнда A и правого операнда B.

AST · строки 2273–2276

```
2275 Возвращает A > B
```

<a id="sym-1305574"></a>

## UKismetMathLibrary::GreaterEqual_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2279 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::GreaterEqual_DateTimeDateTime(FDateTime A,FDateTime B)
```

Результат определяет оператор >= для левого операнда A и правого операнда B.

AST · строки 2279–2282

```
2281 Возвращает A >= B
```

<a id="sym-1305575"></a>

## UKismetMathLibrary::Less_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2285 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Less_DateTimeDateTime(FDateTime A,FDateTime B)
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 2285–2288

```
2287 Возвращает A < B
```

<a id="sym-1305576"></a>

## UKismetMathLibrary::LessEqual_DateTimeDateTime

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2291 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::LessEqual_DateTimeDateTime(FDateTime A,FDateTime B)
```

Результат определяет оператор <= для левого операнда A и правого операнда B.

AST · строки 2291–2294

```
2293 Возвращает A <= B
```

<a id="sym-1305577"></a>

## UKismetMathLibrary::GetDate

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2297 · function

```
KISMET_MATH_INLINE FDateTime UKismetMathLibrary::GetDate(FDateTime A)
```

Возвращает результат A.GetDate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2297–2300

```
2299 Возвращает A.GetDate()
```

<a id="sym-1305578"></a>

## UKismetMathLibrary::GetDay

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2303 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::GetDay(FDateTime A)
```

Возвращает результат A.GetDay без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2303–2306

```
2305 Возвращает A.GetDay()
```

<a id="sym-1305579"></a>

## UKismetMathLibrary::GetDayOfYear

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2309 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::GetDayOfYear(FDateTime A)
```

Возвращает результат A.GetDayOfYear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2309–2312

```
2311 Возвращает A.GetDayOfYear()
```

<a id="sym-1305580"></a>

## UKismetMathLibrary::GetHour

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2315 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::GetHour(FDateTime A)
```

Возвращает результат A.GetHour без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2315–2318

```
2317 Возвращает A.GetHour()
```

<a id="sym-1305581"></a>

## UKismetMathLibrary::GetHour12

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2321 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::GetHour12(FDateTime A)
```

Возвращает результат A.GetHour12 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2321–2324

```
2323 Возвращает A.GetHour12()
```

<a id="sym-1305582"></a>

## UKismetMathLibrary::GetMillisecond

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2327 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::GetMillisecond(FDateTime A)
```

Возвращает результат A.GetMillisecond без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2327–2330

```
2329 Возвращает A.GetMillisecond()
```

<a id="sym-1305583"></a>

## UKismetMathLibrary::GetMinute

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2333 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::GetMinute(FDateTime A)
```

Возвращает результат A.GetMinute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2333–2336

```
2335 Возвращает A.GetMinute()
```

<a id="sym-1305584"></a>

## UKismetMathLibrary::GetMonth

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2339 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::GetMonth(FDateTime A)
```

Возвращает результат A.GetMonth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2339–2342

```
2341 Возвращает A.GetMonth()
```

<a id="sym-1305585"></a>

## UKismetMathLibrary::GetSecond

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2345 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::GetSecond(FDateTime A)
```

Возвращает результат A.GetSecond без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2345–2348

```
2347 Возвращает A.GetSecond()
```

<a id="sym-1305586"></a>

## UKismetMathLibrary::GetTimeOfDay

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2351 · function

```
KISMET_MATH_INLINE FTimespan UKismetMathLibrary::GetTimeOfDay(FDateTime A)
```

Возвращает результат A.GetTimeOfDay без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2351–2354

```
2353 Возвращает A.GetTimeOfDay()
```

<a id="sym-1305587"></a>

## UKismetMathLibrary::GetYear

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2357 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::GetYear(FDateTime A)
```

Возвращает результат A.GetYear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2357–2360

```
2359 Возвращает A.GetYear()
```

<a id="sym-1305588"></a>

## UKismetMathLibrary::IsAfternoon

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2363 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::IsAfternoon(FDateTime A)
```

Возвращает результат A.IsAfternoon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2363–2366

```
2365 Возвращает A.IsAfternoon()
```

<a id="sym-1305589"></a>

## UKismetMathLibrary::IsMorning

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2369 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::IsMorning(FDateTime A)
```

Возвращает результат A.IsMorning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2369–2372

```
2371 Возвращает A.IsMorning()
```

<a id="sym-1305590"></a>

## UKismetMathLibrary::DaysInMonth

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2375 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::DaysInMonth(int32 Year,int32 Month)
```

AST · строки 2375–2384

```
2377 Если ((Month < 1) || (Month > 12))
2379   Вызывает ReportError_DaysInMonth()
2380   Возвращает 0
2383 Возвращает FDateTime::DaysInMonth(Year, Month)
```

<a id="sym-1305591"></a>

## UKismetMathLibrary::DaysInYear

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2387 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::DaysInYear(int32 Year)
```

Возвращает результат FDateTime::DaysInYear с аргументами Year. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2387–2390

```
2389 Возвращает FDateTime::DaysInYear(Year)
```

<a id="sym-1305592"></a>

## UKismetMathLibrary::IsLeapYear

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2393 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::IsLeapYear(int32 Year)
```

Возвращает результат FDateTime::IsLeapYear с аргументами Year. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2393–2396

```
2395 Возвращает FDateTime::IsLeapYear(Year)
```

<a id="sym-1305593"></a>

## UKismetMathLibrary::DateTimeMaxValue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2399 · function

```
KISMET_MATH_INLINE FDateTime UKismetMathLibrary::DateTimeMaxValue()
```

Возвращает результат FDateTime::MaxValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2399–2402

```
2401 Возвращает FDateTime::MaxValue()
```

<a id="sym-1305594"></a>

## UKismetMathLibrary::DateTimeMinValue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2405 · function

```
KISMET_MATH_INLINE FDateTime UKismetMathLibrary::DateTimeMinValue()
```

Возвращает результат FDateTime::MinValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2405–2408

```
2407 Возвращает FDateTime::MinValue()
```

<a id="sym-1305595"></a>

## UKismetMathLibrary::Now

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2411 · function

```
KISMET_MATH_INLINE FDateTime UKismetMathLibrary::Now()
```

Возвращает результат FDateTime::Now без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2411–2414

```
2413 Возвращает FDateTime::Now()
```

<a id="sym-1305596"></a>

## UKismetMathLibrary::Today

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2417 · function

```
KISMET_MATH_INLINE FDateTime UKismetMathLibrary::Today()
```

Возвращает результат FDateTime::Today без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2417–2420

```
2419 Возвращает FDateTime::Today()
```

<a id="sym-1305597"></a>

## UKismetMathLibrary::UtcNow

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2423 · function

```
KISMET_MATH_INLINE FDateTime UKismetMathLibrary::UtcNow()
```

Возвращает результат FDateTime::UtcNow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2423–2426

```
2425 Возвращает FDateTime::UtcNow()
```

<a id="sym-1305598"></a>

## UKismetMathLibrary::DateTimeFromIsoString

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2429 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::DateTimeFromIsoString(FString IsoString,FDateTime & Result)
```

Возвращает результат FDateTime::ParseIso8601 с аргументами *IsoString, Result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2429–2432

```
2431 Возвращает FDateTime::ParseIso8601(*IsoString, Result)
```

<a id="sym-1305599"></a>

## UKismetMathLibrary::DateTimeFromString

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2435 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::DateTimeFromString(FString DateTimeString,FDateTime & Result)
```

Возвращает результат FDateTime::Parse с аргументами DateTimeString, Result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2435–2438

```
2437 Возвращает FDateTime::Parse(DateTimeString, Result)
```

<a id="sym-1305600"></a>

## UKismetMathLibrary::ToUnixTimestamp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2441 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::ToUnixTimestamp(const FDateTime & Time)
```

Возвращает результат Time.ToUnixTimestamp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2441–2444

```
2443 Возвращает Time.ToUnixTimestamp()
```

<a id="sym-1305601"></a>

## UKismetMathLibrary::ToUnixTimestampDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2447 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::ToUnixTimestampDouble(const FDateTime & Time)
```

Возвращает результат Time.ToUnixTimestampDecimal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2447–2450

```
2449 Возвращает Time.ToUnixTimestampDecimal()
```

<a id="sym-1305602"></a>

## UKismetMathLibrary::FromUnixTimestamp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2453 · function

```
KISMET_MATH_INLINE FDateTime UKismetMathLibrary::FromUnixTimestamp(const int64 UnixTime)
```

Возвращает результат FDateTime::FromUnixTimestamp с аргументами UnixTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2453–2456

```
2455 Возвращает FDateTime::FromUnixTimestamp(UnixTime)
```

<a id="sym-1305603"></a>

## UKismetMathLibrary::Add_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2462 · function

```
KISMET_MATH_INLINE FTimespan UKismetMathLibrary::Add_TimespanTimespan(FTimespan A,FTimespan B)
```

AST · строки 2462–2465

```
2464 Возвращает A + B
```

<a id="sym-1305604"></a>

## UKismetMathLibrary::Subtract_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2468 · function

```
KISMET_MATH_INLINE FTimespan UKismetMathLibrary::Subtract_TimespanTimespan(FTimespan A,FTimespan B)
```

AST · строки 2468–2471

```
2470 Возвращает A - B
```

<a id="sym-1305605"></a>

## UKismetMathLibrary::Multiply_TimespanFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2474 · function

```
KISMET_MATH_INLINE FTimespan UKismetMathLibrary::Multiply_TimespanFloat(FTimespan A,float Scalar)
```

AST · строки 2474–2477

```
2476 Возвращает A * Scalar
```

<a id="sym-1305606"></a>

## UKismetMathLibrary::Divide_TimespanFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2480 · function

```
KISMET_MATH_INLINE FTimespan UKismetMathLibrary::Divide_TimespanFloat(FTimespan A,float Scalar)
```

AST · строки 2480–2483

```
2482 Возвращает A / Scalar
```

<a id="sym-1305607"></a>

## UKismetMathLibrary::EqualEqual_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2486 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_TimespanTimespan(FTimespan A,FTimespan B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 2486–2489

```
2488 Возвращает A == B
```

<a id="sym-1305608"></a>

## UKismetMathLibrary::NotEqual_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2492 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_TimespanTimespan(FTimespan A,FTimespan B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 2492–2495

```
2494 Возвращает A != B
```

<a id="sym-1305609"></a>

## UKismetMathLibrary::Greater_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2498 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Greater_TimespanTimespan(FTimespan A,FTimespan B)
```

Результат определяет оператор > для левого операнда A и правого операнда B.

AST · строки 2498–2501

```
2500 Возвращает A > B
```

<a id="sym-1305610"></a>

## UKismetMathLibrary::GreaterEqual_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2504 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::GreaterEqual_TimespanTimespan(FTimespan A,FTimespan B)
```

Результат определяет оператор >= для левого операнда A и правого операнда B.

AST · строки 2504–2507

```
2506 Возвращает A >= B
```

<a id="sym-1305611"></a>

## UKismetMathLibrary::Less_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2510 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Less_TimespanTimespan(FTimespan A,FTimespan B)
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 2510–2513

```
2512 Возвращает A < B
```

<a id="sym-1305612"></a>

## UKismetMathLibrary::LessEqual_TimespanTimespan

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2516 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::LessEqual_TimespanTimespan(FTimespan A,FTimespan B)
```

Результат определяет оператор <= для левого операнда A и правого операнда B.

AST · строки 2516–2519

```
2518 Возвращает A <= B
```

<a id="sym-1305613"></a>

## UKismetMathLibrary::GetDays

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2522 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::GetDays(FTimespan A)
```

Возвращает результат A.GetDays без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2522–2525

```
2524 Возвращает A.GetDays()
```

<a id="sym-1305614"></a>

## UKismetMathLibrary::GetDuration

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2528 · function

```
KISMET_MATH_INLINE FTimespan UKismetMathLibrary::GetDuration(FTimespan A)
```

Возвращает результат A.GetDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2528–2531

```
2530 Возвращает A.GetDuration()
```

<a id="sym-1305615"></a>

## UKismetMathLibrary::GetHours

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2534 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::GetHours(FTimespan A)
```

Возвращает результат A.GetHours без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2534–2537

```
2536 Возвращает A.GetHours()
```

<a id="sym-1305616"></a>

## UKismetMathLibrary::GetMilliseconds

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2540 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::GetMilliseconds(FTimespan A)
```

Возвращает результат A.GetFractionMilli без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2540–2543

```
2542 Возвращает A.GetFractionMilli()
```

<a id="sym-1305617"></a>

## UKismetMathLibrary::GetMinutes

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2546 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::GetMinutes(FTimespan A)
```

Возвращает результат A.GetMinutes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2546–2549

```
2548 Возвращает A.GetMinutes()
```

<a id="sym-1305618"></a>

## UKismetMathLibrary::GetSeconds

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2552 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::GetSeconds(FTimespan A)
```

Возвращает результат A.GetSeconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2552–2555

```
2554 Возвращает A.GetSeconds()
```

<a id="sym-1305619"></a>

## UKismetMathLibrary::GetTotalDays

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2558 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::GetTotalDays(FTimespan A)
```

Возвращает результат A.GetTotalDays без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2558–2561

```
2560 Возвращает A.GetTotalDays()
```

<a id="sym-1305620"></a>

## UKismetMathLibrary::GetTotalHours

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2564 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::GetTotalHours(FTimespan A)
```

Возвращает результат A.GetTotalHours без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2564–2567

```
2566 Возвращает A.GetTotalHours()
```

<a id="sym-1305621"></a>

## UKismetMathLibrary::GetTotalMilliseconds

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2570 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::GetTotalMilliseconds(FTimespan A)
```

Возвращает результат A.GetTotalMilliseconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2570–2573

```
2572 Возвращает A.GetTotalMilliseconds()
```

<a id="sym-1305622"></a>

## UKismetMathLibrary::GetTotalMinutes

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2576 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::GetTotalMinutes(FTimespan A)
```

Возвращает результат A.GetTotalMinutes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2576–2579

```
2578 Возвращает A.GetTotalMinutes()
```

<a id="sym-1305623"></a>

## UKismetMathLibrary::GetTotalSeconds

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2582 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::GetTotalSeconds(FTimespan A)
```

Возвращает результат A.GetTotalSeconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2582–2585

```
2584 Возвращает A.GetTotalSeconds()
```

<a id="sym-1305624"></a>

## UKismetMathLibrary::TimespanMaxValue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2588 · function

```
KISMET_MATH_INLINE FTimespan UKismetMathLibrary::TimespanMaxValue()
```

Возвращает результат FTimespan::MaxValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2588–2591

```
2590 Возвращает FTimespan::MaxValue()
```

<a id="sym-1305625"></a>

## UKismetMathLibrary::TimespanMinValue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2594 · function

```
KISMET_MATH_INLINE FTimespan UKismetMathLibrary::TimespanMinValue()
```

Возвращает результат FTimespan::MinValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2594–2597

```
2596 Возвращает FTimespan::MinValue()
```

<a id="sym-1305626"></a>

## UKismetMathLibrary::TimespanRatio

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2600 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::TimespanRatio(FTimespan A,FTimespan B)
```

AST · строки 2600–2603

```
2602 Возвращает static_cast<float>(FTimespan::Ratio(A, B))
```

<a id="sym-1305627"></a>

## UKismetMathLibrary::TimespanZeroValue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2606 · function

```
KISMET_MATH_INLINE FTimespan UKismetMathLibrary::TimespanZeroValue()
```

Возвращает результат FTimespan::Zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2606–2609

```
2608 Возвращает FTimespan::Zero()
```

<a id="sym-1305628"></a>

## UKismetMathLibrary::TimespanFromString

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2612 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::TimespanFromString(FString TimespanString,FTimespan & Result)
```

Возвращает результат FTimespan::Parse с аргументами TimespanString, Result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2612–2615

```
2614 Возвращает FTimespan::Parse(TimespanString, Result)
```

<a id="sym-1305629"></a>

## UKismetMathLibrary::Conv_ByteToDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2622 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Conv_ByteToDouble(uint8 InByte)
```

AST · строки 2622–2625

```
2624 Возвращает (double)InByte
```

<a id="sym-1305630"></a>

## UKismetMathLibrary::Conv_IntToDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2628 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Conv_IntToDouble(int32 InInt)
```

AST · строки 2628–2631

```
2630 Возвращает (double)InInt
```

<a id="sym-1305631"></a>

## UKismetMathLibrary::Conv_IntToInt64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2634 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::Conv_IntToInt64(int32 InInt)
```

AST · строки 2634–2637

```
2636 Возвращает (int64)InInt
```

<a id="sym-1305632"></a>

## UKismetMathLibrary::Conv_IntToByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2640 · function

```
KISMET_MATH_INLINE uint8 UKismetMathLibrary::Conv_IntToByte(int32 InInt)
```

AST · строки 2640–2643

```
2642 Возвращает (uint8)InInt
```

<a id="sym-1305633"></a>

## UKismetMathLibrary::Conv_Int64ToInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2646 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Conv_Int64ToInt(int64 InInt)
```

AST · строки 2646–2649

```
2648 Возвращает (int32)InInt
```

<a id="sym-1305634"></a>

## UKismetMathLibrary::Conv_DoubleToFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2652 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::Conv_DoubleToFloat(double InDouble)
```

AST · строки 2652–2655

```
2654 Возвращает (float)InDouble
```

<a id="sym-1305635"></a>

## UKismetMathLibrary::Conv_FloatToDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2658 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Conv_FloatToDouble(float InFloat)
```

AST · строки 2658–2661

```
2660 Возвращает (double)InFloat
```

<a id="sym-1305636"></a>

## UKismetMathLibrary::Conv_Int64ToByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2664 · function

```
KISMET_MATH_INLINE uint8 UKismetMathLibrary::Conv_Int64ToByte(int64 InInt)
```

AST · строки 2664–2667

```
2666 Возвращает (uint8)InInt
```

<a id="sym-1305637"></a>

## UKismetMathLibrary::Conv_DoubleToInt64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2670 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::Conv_DoubleToInt64(double InDouble)
```

AST · строки 2670–2673

```
2672 Возвращает (int64)InDouble
```

<a id="sym-1305638"></a>

## UKismetMathLibrary::Conv_Int64ToDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2676 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Conv_Int64ToDouble(int64 InInt)
```

AST · строки 2676–2679

```
2678 Возвращает (double)InInt
```

<a id="sym-1305639"></a>

## UKismetMathLibrary::Conv_IntToIntVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2682 · function

```
KISMET_MATH_INLINE FIntVector UKismetMathLibrary::Conv_IntToIntVector(int32 InInt)
```

Возвращает результат FIntVector с аргументами InInt, InInt, InInt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2682–2685

```
2684 Возвращает FIntVector(InInt, InInt, InInt)
```

<a id="sym-1305640"></a>

## UKismetMathLibrary::Conv_IntToIntVector2

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2688 · function

```
KISMET_MATH_INLINE FIntVector2 UKismetMathLibrary::Conv_IntToIntVector2(int32 InInt)
```

Возвращает результат FIntVector2 с аргументами InInt, InInt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2688–2691

```
2690 Возвращает FIntVector2(InInt, InInt)
```

<a id="sym-1305641"></a>

## UKismetMathLibrary::Conv_IntToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2694 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Conv_IntToVector(int32 InInt)
```

AST · строки 2694–2697

```
2696 Возвращает FVector((float)InInt)
```

<a id="sym-1305642"></a>

## UKismetMathLibrary::Conv_IntToBool

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2700 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Conv_IntToBool(int32 InInt)
```

AST · строки 2700–2703

```
2702 Возвращает InInt == 0 ? false : true
```

<a id="sym-1305643"></a>

## UKismetMathLibrary::Conv_BoolToInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2706 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Conv_BoolToInt(bool InBool)
```

Выбирает возвращаемое выражение по условию InBool. При истинном условии вычисляется 1, при ложном — 0.

AST · строки 2706–2709

```
2708 Возвращает InBool ? 1 : 0
```

<a id="sym-1305644"></a>

## UKismetMathLibrary::Conv_BoolToByte

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2712 · function

```
KISMET_MATH_INLINE uint8 UKismetMathLibrary::Conv_BoolToByte(bool InBool)
```

Выбирает возвращаемое выражение по условию InBool. При истинном условии вычисляется 1, при ложном — 0.

AST · строки 2712–2715

```
2714 Возвращает InBool ? 1 : 0
```

<a id="sym-1305645"></a>

## UKismetMathLibrary::Conv_BoolToDouble

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2718 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::Conv_BoolToDouble(bool InBool)
```

Выбирает возвращаемое выражение по условию InBool. При истинном условии вычисляется 1.0, при ложном — 0.0.

AST · строки 2718–2721

```
2720 Возвращает InBool ? 1.0 : 0.0
```

<a id="sym-1305646"></a>

## UKismetMathLibrary::Conv_ByteToInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2724 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::Conv_ByteToInt(uint8 InByte)
```

AST · строки 2724–2727

```
2726 Возвращает (int32)InByte
```

<a id="sym-1305647"></a>

## UKismetMathLibrary::Conv_ByteToInt64

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2730 · function

```
KISMET_MATH_INLINE int64 UKismetMathLibrary::Conv_ByteToInt64(uint8 InByte)
```

AST · строки 2730–2733

```
2732 Возвращает (int64)InByte
```

<a id="sym-1305648"></a>

## UKismetMathLibrary::Conv_RotatorToTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2736 · function

```
KISMET_MATH_INLINE FTransform UKismetMathLibrary::Conv_RotatorToTransform(const FRotator & InRotator)
```

Возвращает результат FTransform с аргументами InRotator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2736–2739

```
2738 Возвращает FTransform(InRotator)
```

<a id="sym-1305649"></a>

## UKismetMathLibrary::Conv_RotatorToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2742 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Conv_RotatorToVector(FRotator InRot)
```

Возвращает результат InRot.Vector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2742–2745

```
2744 Возвращает InRot.Vector()
```

<a id="sym-1305650"></a>

## UKismetMathLibrary::Conv_IntVectorToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2748 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Conv_IntVectorToVector(const FIntVector & InIntVector)
```

Возвращает результат FVector с аргументами InIntVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2748–2751

```
2750 Возвращает FVector(InIntVector)
```

<a id="sym-1305651"></a>

## UKismetMathLibrary::Conv_IntVector2ToVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2754 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Conv_IntVector2ToVector2D(const FIntVector2 & InIntVector2)
```

Возвращает результат FVector2D с аргументами InIntVector2.X, InIntVector2.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2754–2757

```
2756 Возвращает FVector2D(InIntVector2.X, InIntVector2.Y)
```

<a id="sym-1305652"></a>

## UKismetMathLibrary::Conv_ColorToLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2760 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::Conv_ColorToLinearColor(FColor InColor)
```

Возвращает результат FLinearColor с аргументами InColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2760–2763

```
2762 Возвращает FLinearColor(InColor)
```

<a id="sym-1305653"></a>

## UKismetMathLibrary::Conv_DoubleToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2766 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Conv_DoubleToVector(double InDouble)
```

Возвращает результат FVector с аргументами InDouble. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2766–2769

```
2768 Возвращает FVector(InDouble)
```

<a id="sym-1305654"></a>

## UKismetMathLibrary::Conv_DoubleToVector2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2772 · function

```
KISMET_MATH_INLINE FVector2D UKismetMathLibrary::Conv_DoubleToVector2D(double InDouble)
```

Возвращает результат FVector2D с аргументами InDouble. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2772–2775

```
2774 Возвращает FVector2D(InDouble)
```

<a id="sym-1305655"></a>

## UKismetMathLibrary::Conv_DoubleToLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2778 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::Conv_DoubleToLinearColor(double InDouble)
```

AST · строки 2778–2783

```
2781 Объявляет — float Value = static_cast<float>(InDouble);
2782 Возвращает FLinearColor(Value, Value, Value)
```

<a id="sym-1305656"></a>

## UKismetMathLibrary::MakeBox

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2786 · function

```
KISMET_MATH_INLINE FBox UKismetMathLibrary::MakeBox(FVector Min,FVector Max)
```

Возвращает результат FBox с аргументами Min, Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2786–2789

```
2788 Возвращает FBox(Min, Max)
```

<a id="sym-1305657"></a>

## UKismetMathLibrary::MakeBox2D

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2792 · function

```
KISMET_MATH_INLINE FBox2D UKismetMathLibrary::MakeBox2D(FVector2D Min,FVector2D Max)
```

Возвращает результат FBox2D с аргументами Min, Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2792–2795

```
2794 Возвращает FBox2D(Min, Max)
```

<a id="sym-1305658"></a>

## UKismetMathLibrary::MakeBoxSphereBounds

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2798 · function

```
KISMET_MATH_INLINE FBoxSphereBounds UKismetMathLibrary::MakeBoxSphereBounds(FVector Origin,FVector BoxExtent,float SphereRadius)
```

Возвращает результат FBoxSphereBounds с аргументами Origin, BoxExtent, SphereRadius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2798–2801

```
2800 Возвращает FBoxSphereBounds(Origin, BoxExtent, SphereRadius)
```

<a id="sym-1305659"></a>

## UKismetMathLibrary::BreakBoxSphereBounds

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2804 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::BreakBoxSphereBounds(const FBoxSphereBounds & InBoxSphereBounds,FVector & Origin,FVector & BoxExtent,float & SphereRadius)
```

AST · строки 2804–2809

```
2806 Записывает в Origin значение InBoxSphereBounds.Origin
2807 Записывает в BoxExtent значение InBoxSphereBounds.BoxExtent
2808 Записывает в SphereRadius значение (float)InBoxSphereBounds.SphereRadius
```

<a id="sym-1305660"></a>

## UKismetMathLibrary::MakeRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2812 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::MakeRotator(float Roll,float Pitch,float Yaw)
```

Возвращает результат FRotator с аргументами Pitch,Yaw,Roll. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2812–2815

```
2814 Возвращает FRotator(Pitch,Yaw,Roll)
```

<a id="sym-1305661"></a>

## UKismetMathLibrary::FindLookAtRotation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2818 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::FindLookAtRotation(const FVector & Start,const FVector & Target)
```

Возвращает результат MakeRotFromX с аргументами Target - Start. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2818–2821

```
2820 Возвращает MakeRotFromX(Target - Start)
```

<a id="sym-1305662"></a>

## UKismetMathLibrary::MakeRotFromX

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2824 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::MakeRotFromX(const FVector & X)
```

AST · строки 2824–2827

```
2826 Возвращает FRotationMatrix::MakeFromX(X).Rotator()
```

<a id="sym-1305663"></a>

## UKismetMathLibrary::MakeRotFromY

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2830 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::MakeRotFromY(const FVector & Y)
```

AST · строки 2830–2833

```
2832 Возвращает FRotationMatrix::MakeFromY(Y).Rotator()
```

<a id="sym-1305664"></a>

## UKismetMathLibrary::MakeRotFromZ

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2836 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::MakeRotFromZ(const FVector & Z)
```

AST · строки 2836–2839

```
2838 Возвращает FRotationMatrix::MakeFromZ(Z).Rotator()
```

<a id="sym-1305665"></a>

## UKismetMathLibrary::MakeRotFromXY

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2842 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::MakeRotFromXY(const FVector & X,const FVector & Y)
```

AST · строки 2842–2845

```
2844 Возвращает FRotationMatrix::MakeFromXY(X, Y).Rotator()
```

<a id="sym-1305666"></a>

## UKismetMathLibrary::MakeRotFromXZ

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2848 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::MakeRotFromXZ(const FVector & X,const FVector & Z)
```

AST · строки 2848–2851

```
2850 Возвращает FRotationMatrix::MakeFromXZ(X, Z).Rotator()
```

<a id="sym-1305667"></a>

## UKismetMathLibrary::MakeRotFromYX

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2854 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::MakeRotFromYX(const FVector & Y,const FVector & X)
```

AST · строки 2854–2857

```
2856 Возвращает FRotationMatrix::MakeFromYX(Y, X).Rotator()
```

<a id="sym-1305668"></a>

## UKismetMathLibrary::MakeRotFromYZ

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2860 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::MakeRotFromYZ(const FVector & Y,const FVector & Z)
```

AST · строки 2860–2863

```
2862 Возвращает FRotationMatrix::MakeFromYZ(Y, Z).Rotator()
```

<a id="sym-1305669"></a>

## UKismetMathLibrary::MakeRotFromZX

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2866 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::MakeRotFromZX(const FVector & Z,const FVector & X)
```

AST · строки 2866–2869

```
2868 Возвращает FRotationMatrix::MakeFromZX(Z, X).Rotator()
```

<a id="sym-1305670"></a>

## UKismetMathLibrary::MakeRotFromZY

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2872 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::MakeRotFromZY(const FVector & Z,const FVector & Y)
```

AST · строки 2872–2875

```
2874 Возвращает FRotationMatrix::MakeFromZY(Z, Y).Rotator()
```

<a id="sym-1305671"></a>

## UKismetMathLibrary::BreakRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2878 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::BreakRotator(FRotator InRot,float & Roll,float & Pitch,float & Yaw)
```

AST · строки 2878–2883

```
2880 Записывает в Pitch значение static_cast<float>(InRot.Pitch)
2881 Записывает в Yaw значение static_cast<float>(InRot.Yaw)
2882 Записывает в Roll значение static_cast<float>(InRot.Roll)
```

<a id="sym-1305672"></a>

## UKismetMathLibrary::Conv_MatrixToTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2890 · function

```
KISMET_MATH_INLINE FTransform UKismetMathLibrary::Conv_MatrixToTransform(const FMatrix & InMatrix)
```

Возвращает результат FTransform с аргументами InMatrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2890–2893

```
2892 Возвращает FTransform(InMatrix)
```

<a id="sym-1305673"></a>

## UKismetMathLibrary::Conv_MatrixToRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2896 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::Conv_MatrixToRotator(const FMatrix & InMatrix)
```

Возвращает результат InMatrix.Rotator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2896–2899

```
2898 Возвращает InMatrix.Rotator()
```

<a id="sym-1305674"></a>

## UKismetMathLibrary::Matrix_GetOrigin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2902 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Matrix_GetOrigin(const FMatrix & InMatrix)
```

Возвращает результат InMatrix.GetOrigin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2902–2905

```
2904 Возвращает InMatrix.GetOrigin()
```

<a id="sym-1305675"></a>

## UKismetMathLibrary::Matrix_Identity

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2908 · function

```
KISMET_MATH_INLINE FMatrix UKismetMathLibrary::Matrix_Identity()
```

AST · строки 2908–2911

```
2910 Возвращает FMatrix::Identity
```

<a id="sym-1305676"></a>

## UKismetMathLibrary::Multiply_MatrixMatrix

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2914 · function

```
KISMET_MATH_INLINE FMatrix UKismetMathLibrary::Multiply_MatrixMatrix(const FMatrix & A,const FMatrix & B)
```

AST · строки 2914–2917

```
2916 Возвращает A * B
```

<a id="sym-1305677"></a>

## UKismetMathLibrary::Add_MatrixMatrix

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2920 · function

```
KISMET_MATH_INLINE FMatrix UKismetMathLibrary::Add_MatrixMatrix(const FMatrix & A,const FMatrix & B)
```

AST · строки 2920–2923

```
2922 Возвращает A + B
```

<a id="sym-1305678"></a>

## UKismetMathLibrary::Multiply_MatrixFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2926 · function

```
KISMET_MATH_INLINE FMatrix UKismetMathLibrary::Multiply_MatrixFloat(const FMatrix & A,double B)
```

AST · строки 2926–2929

```
2928 Возвращает A * B
```

<a id="sym-1305679"></a>

## UKismetMathLibrary::EqualEqual_MatrixMatrix

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2932 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_MatrixMatrix(const FMatrix & A,const FMatrix & B,float Tolerance)
```

Возвращает результат A.Equals с аргументами B, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2932–2935

```
2934 Возвращает A.Equals(B, Tolerance)
```

<a id="sym-1305680"></a>

## UKismetMathLibrary::NotEqual_MatrixMatrix

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2938 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_MatrixMatrix(const FMatrix & A,const FMatrix & B,float Tolerance)
```

AST · строки 2938–2941

```
2940 Возвращает !(A.Equals(B, Tolerance))
```

<a id="sym-1305681"></a>

## UKismetMathLibrary::Matrix_TransformVector4

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2944 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::Matrix_TransformVector4(const FMatrix & M,FVector4 V)
```

Возвращает результат M.TransformFVector4 с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2944–2947

```
2946 Возвращает M.TransformFVector4(V)
```

<a id="sym-1305682"></a>

## UKismetMathLibrary::Matrix_TransformPosition

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2950 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::Matrix_TransformPosition(const FMatrix & M,FVector V)
```

Возвращает результат M.TransformPosition с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2950–2953

```
2952 Возвращает M.TransformPosition(V)
```

<a id="sym-1305683"></a>

## UKismetMathLibrary::Matrix_InverseTransformPosition

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2956 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Matrix_InverseTransformPosition(const FMatrix & M,FVector V)
```

Возвращает результат M.InverseTransformPosition с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2956–2959

```
2958 Возвращает M.InverseTransformPosition(V)
```

<a id="sym-1305684"></a>

## UKismetMathLibrary::Matrix_TransformVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2962 · function

```
KISMET_MATH_INLINE FVector4 UKismetMathLibrary::Matrix_TransformVector(const FMatrix & M,FVector V)
```

Возвращает результат M.TransformVector с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2962–2965

```
2964 Возвращает M.TransformVector(V)
```

<a id="sym-1305685"></a>

## UKismetMathLibrary::Matrix_InverseTransformVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2968 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Matrix_InverseTransformVector(const FMatrix & M,FVector V)
```

Возвращает результат M.InverseTransformVector с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2968–2971

```
2970 Возвращает M.InverseTransformVector(V)
```

<a id="sym-1305686"></a>

## UKismetMathLibrary::Matrix_GetTransposed

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2974 · function

```
KISMET_MATH_INLINE FMatrix UKismetMathLibrary::Matrix_GetTransposed(const FMatrix & M)
```

Возвращает результат M.GetTransposed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2974–2977

```
2976 Возвращает M.GetTransposed()
```

<a id="sym-1305687"></a>

## UKismetMathLibrary::Matrix_GetDeterminant

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2980 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::Matrix_GetDeterminant(const FMatrix & M)
```

AST · строки 2980–2983

```
2982 Возвращает static_cast<float>(M.Determinant())
```

<a id="sym-1305688"></a>

## UKismetMathLibrary::Matrix_GetRotDeterminant

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2986 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::Matrix_GetRotDeterminant(const FMatrix & M)
```

AST · строки 2986–2989

```
2988 Возвращает static_cast<float>(M.RotDeterminant())
```

<a id="sym-1305689"></a>

## UKismetMathLibrary::Matrix_GetInverse

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2992 · function

```
KISMET_MATH_INLINE FMatrix UKismetMathLibrary::Matrix_GetInverse(const FMatrix & M)
```

Возвращает результат M.Inverse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2992–2995

```
2994 Возвращает M.Inverse()
```

<a id="sym-1305690"></a>

## UKismetMathLibrary::Matrix_GetTransposeAdjoint

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 2998 · function

```
KISMET_MATH_INLINE FMatrix UKismetMathLibrary::Matrix_GetTransposeAdjoint(const FMatrix & M)
```

Возвращает результат M.TransposeAdjoint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2998–3001

```
3000 Возвращает M.TransposeAdjoint()
```

<a id="sym-1305691"></a>

## UKismetMathLibrary::Matrix_RemoveScaling

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3004 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Matrix_RemoveScaling(FMatrix & M,float Tolerance)
```

Передаёт управление M.RemoveScaling с аргументами Tolerance. Сам вызов записан как отдельная инструкция.

AST · строки 3004–3007

```
3006 Вызывает M.RemoveScaling(Tolerance)
```

<a id="sym-1305692"></a>

## UKismetMathLibrary::Matrix_GetMatrixWithoutScale

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3010 · function

```
KISMET_MATH_INLINE FMatrix UKismetMathLibrary::Matrix_GetMatrixWithoutScale(const FMatrix & M,float Tolerance)
```

Возвращает результат M.GetMatrixWithoutScale с аргументами Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3010–3013

```
3012 Возвращает M.GetMatrixWithoutScale(Tolerance)
```

<a id="sym-1305693"></a>

## UKismetMathLibrary::Matrix_GetScaleVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3016 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Matrix_GetScaleVector(const FMatrix & M,float Tolerance)
```

Возвращает результат M.GetScaleVector с аргументами Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3016–3019

```
3018 Возвращает M.GetScaleVector(Tolerance)
```

<a id="sym-1305694"></a>

## UKismetMathLibrary::Matrix_RemoveTranslation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3022 · function

```
KISMET_MATH_INLINE FMatrix UKismetMathLibrary::Matrix_RemoveTranslation(const FMatrix & M)
```

Возвращает результат M.RemoveTranslation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3022–3025

```
3024 Возвращает M.RemoveTranslation()
```

<a id="sym-1305695"></a>

## UKismetMathLibrary::Matrix_ConcatenateTranslation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3028 · function

```
KISMET_MATH_INLINE FMatrix UKismetMathLibrary::Matrix_ConcatenateTranslation(const FMatrix & M,FVector Translation)
```

Возвращает результат M.ConcatTranslation с аргументами Translation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3028–3031

```
3030 Возвращает M.ConcatTranslation(Translation)
```

<a id="sym-1305696"></a>

## UKismetMathLibrary::Matrix_ContainsNaN

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3034 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Matrix_ContainsNaN(const FMatrix & M)
```

Возвращает результат M.ContainsNaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3034–3037

```
3036 Возвращает M.ContainsNaN()
```

<a id="sym-1305697"></a>

## UKismetMathLibrary::Matrix_ScaleTranslation

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3040 · function

```
KISMET_MATH_INLINE FMatrix UKismetMathLibrary::Matrix_ScaleTranslation(const FMatrix & M,FVector Scale3D)
```

AST · строки 3040–3045

```
3042 Объявляет — FMatrix ScaledMatrix = M;
3043 Вызывает ScaledMatrix.ScaleTranslation(Scale3D)
3044 Возвращает ScaledMatrix
```

<a id="sym-1305698"></a>

## UKismetMathLibrary::Matrix_GetMaximumAxisScale

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3048 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::Matrix_GetMaximumAxisScale(const FMatrix & M)
```

AST · строки 3048–3051

```
3050 Возвращает static_cast<float>(M.GetMaximumAxisScale())
```

<a id="sym-1305699"></a>

## UKismetMathLibrary::Matrix_ApplyScale

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3054 · function

```
KISMET_MATH_INLINE FMatrix UKismetMathLibrary::Matrix_ApplyScale(const FMatrix & M,float Scale)
```

Возвращает результат M.ApplyScale с аргументами Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3054–3057

```
3056 Возвращает M.ApplyScale(Scale)
```

<a id="sym-1305700"></a>

## UKismetMathLibrary::Matrix_GetScaledAxis

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3060 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Matrix_GetScaledAxis(const FMatrix & M,TEnumAsByte<EAxis::Type> Axis)
```

Возвращает результат M.GetScaledAxis с аргументами Axis. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3060–3063

```
3062 Возвращает M.GetScaledAxis(Axis)
```

<a id="sym-1305701"></a>

## UKismetMathLibrary::Matrix_GetScaledAxes

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3066 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Matrix_GetScaledAxes(const FMatrix & M,FVector & X,FVector & Y,FVector & Z)
```

Передаёт управление M.GetScaledAxes с аргументами X, Y, Z. Сам вызов записан как отдельная инструкция.

AST · строки 3066–3069

```
3068 Вызывает M.GetScaledAxes(X, Y, Z)
```

<a id="sym-1305702"></a>

## UKismetMathLibrary::Matrix_GetUnitAxis

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3072 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Matrix_GetUnitAxis(const FMatrix & M,TEnumAsByte<EAxis::Type> Axis)
```

Возвращает результат M.GetUnitAxis с аргументами Axis. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3072–3075

```
3074 Возвращает M.GetUnitAxis(Axis)
```

<a id="sym-1305703"></a>

## UKismetMathLibrary::Matrix_GetUnitAxes

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3078 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Matrix_GetUnitAxes(const FMatrix & M,FVector & X,FVector & Y,FVector & Z)
```

Передаёт управление M.GetUnitAxes с аргументами X, Y, Z. Сам вызов записан как отдельная инструкция.

AST · строки 3078–3081

```
3080 Вызывает M.GetUnitAxes(X, Y, Z)
```

<a id="sym-1305704"></a>

## UKismetMathLibrary::Matrix_SetAxis

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3084 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Matrix_SetAxis(FMatrix & M,TEnumAsByte<EAxis::Type> Axis,FVector AxisVector)
```

AST · строки 3084–3087

```
3086 Вызывает M.SetAxis(StaticCast<int32>(Axis), AxisVector)
```

<a id="sym-1305705"></a>

## UKismetMathLibrary::Matrix_SetOrigin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3090 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Matrix_SetOrigin(FMatrix & M,FVector NewOrigin)
```

Передаёт управление M.SetOrigin с аргументами NewOrigin. Сам вызов записан как отдельная инструкция.

AST · строки 3090–3093

```
3092 Вызывает M.SetOrigin(NewOrigin)
```

<a id="sym-1305706"></a>

## UKismetMathLibrary::Matrix_GetColumn

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3096 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Matrix_GetColumn(const FMatrix & M,TEnumAsByte<EMatrixColumns::Type> Column)
```

AST · строки 3096–3099

```
3098 Возвращает M.GetColumn(StaticCast<int32>(Column))
```

<a id="sym-1305707"></a>

## UKismetMathLibrary::Matrix_SetColumn

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3102 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Matrix_SetColumn(FMatrix & M,TEnumAsByte<EMatrixColumns::Type> Column,FVector Value)
```

AST · строки 3102–3105

```
3104 Вызывает M.SetColumn(StaticCast<int32>(Column), Value)
```

<a id="sym-1305708"></a>

## UKismetMathLibrary::Matrix_GetRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3108 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::Matrix_GetRotator(const FMatrix & M)
```

Возвращает результат M.Rotator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3108–3111

```
3110 Возвращает M.Rotator()
```

<a id="sym-1305709"></a>

## UKismetMathLibrary::Matrix_ToQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3114 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Matrix_ToQuat(const FMatrix & M)
```

Возвращает результат M.ToQuat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3114–3117

```
3116 Возвращает M.ToQuat()
```

<a id="sym-1305710"></a>

## UKismetMathLibrary::Matrix_GetFrustumNearPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3120 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Matrix_GetFrustumNearPlane(const FMatrix & M,FPlane & OutPlane)
```

Возвращает результат M.GetFrustumNearPlane с аргументами OutPlane. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3120–3123

```
3122 Возвращает M.GetFrustumNearPlane(OutPlane)
```

<a id="sym-1305711"></a>

## UKismetMathLibrary::Matrix_GetFrustumFarPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3126 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Matrix_GetFrustumFarPlane(const FMatrix & M,FPlane & OutPlane)
```

Возвращает результат M.GetFrustumFarPlane с аргументами OutPlane. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3126–3129

```
3128 Возвращает M.GetFrustumFarPlane(OutPlane)
```

<a id="sym-1305712"></a>

## UKismetMathLibrary::Matrix_GetFrustumLeftPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3132 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Matrix_GetFrustumLeftPlane(const FMatrix & M,FPlane & OutPlane)
```

Возвращает результат M.GetFrustumLeftPlane с аргументами OutPlane. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3132–3135

```
3134 Возвращает M.GetFrustumLeftPlane(OutPlane)
```

<a id="sym-1305713"></a>

## UKismetMathLibrary::Matrix_GetFrustumRightPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3138 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Matrix_GetFrustumRightPlane(const FMatrix & M,FPlane & OutPlane)
```

Возвращает результат M.GetFrustumRightPlane с аргументами OutPlane. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3138–3141

```
3140 Возвращает M.GetFrustumRightPlane(OutPlane)
```

<a id="sym-1305714"></a>

## UKismetMathLibrary::Matrix_GetFrustumTopPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3144 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Matrix_GetFrustumTopPlane(const FMatrix & M,FPlane & OutPlane)
```

Возвращает результат M.GetFrustumTopPlane с аргументами OutPlane. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3144–3147

```
3146 Возвращает M.GetFrustumTopPlane(OutPlane)
```

<a id="sym-1305715"></a>

## UKismetMathLibrary::Matrix_GetFrustumBottomPlane

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3150 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Matrix_GetFrustumBottomPlane(const FMatrix & M,FPlane & OutPlane)
```

Возвращает результат M.GetFrustumBottomPlane с аргументами OutPlane. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3150–3153

```
3152 Возвращает M.GetFrustumBottomPlane(OutPlane)
```

<a id="sym-1305716"></a>

## UKismetMathLibrary::Matrix_Mirror

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3156 · function

```
KISMET_MATH_INLINE FMatrix UKismetMathLibrary::Matrix_Mirror(const FMatrix & M,TEnumAsByte<EAxis::Type> MirrorAxis,TEnumAsByte<EAxis::Type> FlipAxis)
```

AST · строки 3156–3161

```
3158 Объявляет — FMatrix MirrorMatrix = M;
3159 Вызывает MirrorMatrix.Mirror(MirrorAxis, FlipAxis)
3160 Возвращает MirrorMatrix
```

<a id="sym-1305717"></a>

## UKismetMathLibrary::Quat_Identity

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3167 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Quat_Identity()
```

AST · строки 3167–3170

```
3169 Возвращает FQuat::Identity
```

<a id="sym-1305718"></a>

## UKismetMathLibrary::EqualEqual_QuatQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3173 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_QuatQuat(const FQuat & A,const FQuat & B,float Tolerance)
```

Возвращает результат A.Equals с аргументами B, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3173–3176

```
3175 Возвращает A.Equals(B, Tolerance)
```

<a id="sym-1305719"></a>

## UKismetMathLibrary::NotEqual_QuatQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3179 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_QuatQuat(const FQuat & A,const FQuat & B,float Tolerance)
```

AST · строки 3179–3182

```
3181 Возвращает !A.Equals(B, Tolerance)
```

<a id="sym-1305720"></a>

## UKismetMathLibrary::Add_QuatQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3185 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Add_QuatQuat(const FQuat & A,const FQuat & B)
```

AST · строки 3185–3188

```
3187 Возвращает A + B
```

<a id="sym-1305721"></a>

## UKismetMathLibrary::Subtract_QuatQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3191 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Subtract_QuatQuat(const FQuat & A,const FQuat & B)
```

AST · строки 3191–3194

```
3193 Возвращает A - B
```

<a id="sym-1305722"></a>

## UKismetMathLibrary::Multiply_QuatQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3197 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Multiply_QuatQuat(const FQuat & A,const FQuat & B)
```

AST · строки 3197–3200

```
3199 Возвращает A * B
```

<a id="sym-1305723"></a>

## UKismetMathLibrary::MakeQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3203 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::MakeQuat(float X,float Y,float Z,float W)
```

Возвращает результат FQuat с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3203–3206

```
3205 Возвращает FQuat(X, Y, Z, W)
```

<a id="sym-1305724"></a>

## UKismetMathLibrary::BreakQuat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3209 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::BreakQuat(const FQuat & InQuat,float & X,float & Y,float & Z,float & W)
```

AST · строки 3209–3215

```
3211 Записывает в X значение static_cast<float>(InQuat.X)
3212 Записывает в Y значение static_cast<float>(InQuat.Y)
3213 Записывает в Z значение static_cast<float>(InQuat.Z)
3214 Записывает в W значение static_cast<float>(InQuat.W)
```

<a id="sym-1305725"></a>

## UKismetMathLibrary::Quat_IsIdentity

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3218 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Quat_IsIdentity(const FQuat & Q,float Tolerance)
```

Возвращает результат Q.IsIdentity с аргументами Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3218–3221

```
3220 Возвращает Q.IsIdentity(Tolerance)
```

<a id="sym-1305726"></a>

## UKismetMathLibrary::Quat_IsNormalized

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3224 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Quat_IsNormalized(const FQuat & Q)
```

Возвращает результат Q.IsNormalized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3224–3227

```
3226 Возвращает Q.IsNormalized()
```

<a id="sym-1305727"></a>

## UKismetMathLibrary::Quat_IsFinite

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3230 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Quat_IsFinite(const FQuat & Q)
```

AST · строки 3230–3233

```
3232 Возвращает !Q.ContainsNaN()
```

<a id="sym-1305728"></a>

## UKismetMathLibrary::Quat_IsNonFinite

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3236 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::Quat_IsNonFinite(const FQuat & Q)
```

Возвращает результат Q.ContainsNaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3236–3239

```
3238 Возвращает Q.ContainsNaN()
```

<a id="sym-1305729"></a>

## UKismetMathLibrary::Quat_AngularDistance

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3242 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::Quat_AngularDistance(const FQuat & A,const FQuat & B)
```

AST · строки 3242–3245

```
3244 Возвращает static_cast<float>(A.AngularDistance(B))
```

<a id="sym-1305730"></a>

## UKismetMathLibrary::Quat_EnforceShortestArcWith

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3248 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Quat_EnforceShortestArcWith(FQuat & A,const FQuat & B)
```

Передаёт управление A.EnforceShortestArcWith с аргументами B. Сам вызов записан как отдельная инструкция.

AST · строки 3248–3251

```
3250 Вызывает A.EnforceShortestArcWith(B)
```

<a id="sym-1305731"></a>

## UKismetMathLibrary::Quat_GetShortestArcWith

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3254 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Quat_GetShortestArcWith(const FQuat & A,const FQuat & B)
```

Возвращает результат A.GetShortestArcWith с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3254–3257

```
3256 Возвращает A.GetShortestArcWith(B)
```

<a id="sym-1305732"></a>

## UKismetMathLibrary::Quat_Euler

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3260 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Quat_Euler(const FQuat & Q)
```

Возвращает результат Q.Euler без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3260–3263

```
3262 Возвращает Q.Euler()
```

<a id="sym-1305733"></a>

## UKismetMathLibrary::Quat_Exp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3266 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Quat_Exp(const FQuat & Q)
```

Возвращает результат Q.Exp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3266–3269

```
3268 Возвращает Q.Exp()
```

<a id="sym-1305734"></a>

## UKismetMathLibrary::Quat_GetAngle

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3272 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::Quat_GetAngle(const FQuat & Q)
```

AST · строки 3272–3275

```
3274 Возвращает static_cast<float>(Q.GetAngle())
```

<a id="sym-1305735"></a>

## UKismetMathLibrary::Quat_GetAxisX

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3278 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Quat_GetAxisX(const FQuat & Q)
```

Возвращает результат Q.GetAxisX без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3278–3281

```
3280 Возвращает Q.GetAxisX()
```

<a id="sym-1305736"></a>

## UKismetMathLibrary::Quat_GetAxisY

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3284 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Quat_GetAxisY(const FQuat & Q)
```

Возвращает результат Q.GetAxisY без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3284–3287

```
3286 Возвращает Q.GetAxisY()
```

<a id="sym-1305737"></a>

## UKismetMathLibrary::Quat_GetAxisZ

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3290 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Quat_GetAxisZ(const FQuat & Q)
```

Возвращает результат Q.GetAxisZ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3290–3293

```
3292 Возвращает Q.GetAxisZ()
```

<a id="sym-1305738"></a>

## UKismetMathLibrary::Quat_VectorForward

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3296 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Quat_VectorForward(const FQuat & Q)
```

Возвращает результат Q.GetForwardVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3296–3299

```
3298 Возвращает Q.GetForwardVector()
```

<a id="sym-1305739"></a>

## UKismetMathLibrary::Quat_VectorRight

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3302 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Quat_VectorRight(const FQuat & Q)
```

Возвращает результат Q.GetRightVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3302–3305

```
3304 Возвращает Q.GetRightVector()
```

<a id="sym-1305740"></a>

## UKismetMathLibrary::Quat_VectorUp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3308 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Quat_VectorUp(const FQuat & Q)
```

Возвращает результат Q.GetUpVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3308–3311

```
3310 Возвращает Q.GetUpVector()
```

<a id="sym-1305741"></a>

## UKismetMathLibrary::Quat_Normalize

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3314 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Quat_Normalize(FQuat & Q,float Tolerance)
```

Передаёт управление Q.Normalize с аргументами Tolerance. Сам вызов записан как отдельная инструкция.

AST · строки 3314–3317

```
3316 Вызывает Q.Normalize(Tolerance)
```

<a id="sym-1305742"></a>

## UKismetMathLibrary::Quat_Normalized

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3320 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Quat_Normalized(const FQuat & Q,float Tolerance)
```

Возвращает результат Q.GetNormalized с аргументами Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3320–3323

```
3322 Возвращает Q.GetNormalized(Tolerance)
```

<a id="sym-1305743"></a>

## UKismetMathLibrary::Quat_GetRotationAxis

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3326 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Quat_GetRotationAxis(const FQuat & Q)
```

Возвращает результат Q.GetRotationAxis без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3326–3329

```
3328 Возвращает Q.GetRotationAxis()
```

<a id="sym-1305744"></a>

## UKismetMathLibrary::Quat_Inversed

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3332 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Quat_Inversed(const FQuat & Q)
```

Возвращает результат Q.Inverse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3332–3335

```
3334 Возвращает Q.Inverse()
```

<a id="sym-1305745"></a>

## UKismetMathLibrary::Quat_Log

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3338 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Quat_Log(const FQuat & Q)
```

Возвращает результат Q.Log без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3338–3341

```
3340 Возвращает Q.Log()
```

<a id="sym-1305746"></a>

## UKismetMathLibrary::Quat_SetComponents

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3344 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Quat_SetComponents(FQuat & Q,float X,float Y,float Z,float W)
```

AST · строки 3344–3350

```
3346 Записывает в Q.X значение X
3347 Записывает в Q.Y значение Y
3348 Записывает в Q.Z значение Z
3349 Записывает в Q.W значение W
```

<a id="sym-1305747"></a>

## UKismetMathLibrary::Quat_SetFromEuler

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3353 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::Quat_SetFromEuler(FQuat & Q,const FVector & Euler)
```

AST · строки 3353–3356

```
3355 Записывает в Q значение FQuat::MakeFromEuler(Euler)
```

<a id="sym-1305748"></a>

## UKismetMathLibrary::Quat_MakeFromEuler

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3359 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Quat_MakeFromEuler(const FVector & Euler)
```

Возвращает результат FQuat::MakeFromEuler с аргументами Euler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3359–3362

```
3361 Возвращает FQuat::MakeFromEuler(Euler)
```

<a id="sym-1305749"></a>

## UKismetMathLibrary::Quat_Rotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3365 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::Quat_Rotator(const FQuat & Q)
```

Возвращает результат Q.Rotator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3365–3368

```
3367 Возвращает Q.Rotator()
```

<a id="sym-1305750"></a>

## UKismetMathLibrary::Quat_ToRotationVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3371 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Quat_ToRotationVector(const FQuat & Q)
```

AST · строки 3371–3374

```
3373 Возвращает FMath::RadiansToDegrees(Q.ToRotationVector())
```

<a id="sym-1305751"></a>

## UKismetMathLibrary::Quat_MakeFromRotationVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3377 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Quat_MakeFromRotationVector(const FVector & V)
```

AST · строки 3377–3380

```
3379 Возвращает FQuat::MakeFromRotationVector(FMath::DegreesToRadians(V))
```

<a id="sym-1305752"></a>

## UKismetMathLibrary::Conv_RotatorToQuaternion

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3383 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Conv_RotatorToQuaternion(FRotator InRot)
```

Возвращает результат InRot.Quaternion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3383–3386

```
3385 Возвращает InRot.Quaternion()
```

<a id="sym-1305753"></a>

## UKismetMathLibrary::Quat_Size

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3389 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::Quat_Size(const FQuat & Q)
```

AST · строки 3389–3392

```
3391 Возвращает static_cast<float>(Q.Size())
```

<a id="sym-1305754"></a>

## UKismetMathLibrary::Quat_SizeSquared

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3395 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::Quat_SizeSquared(const FQuat & Q)
```

AST · строки 3395–3398

```
3397 Возвращает static_cast<float>(Q.SizeSquared())
```

<a id="sym-1305755"></a>

## UKismetMathLibrary::Quat_RotateVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3401 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Quat_RotateVector(const FQuat & Q,const FVector & V)
```

Возвращает результат Q.RotateVector с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3401–3404

```
3403 Возвращает Q.RotateVector(V)
```

<a id="sym-1305756"></a>

## UKismetMathLibrary::Quat_UnrotateVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3407 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Quat_UnrotateVector(const FQuat & Q,const FVector & V)
```

Возвращает результат Q.UnrotateVector с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3407–3410

```
3409 Возвращает Q.UnrotateVector(V)
```

<a id="sym-1305757"></a>

## UKismetMathLibrary::Quat_Slerp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3413 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Quat_Slerp(const FQuat & A,const FQuat & B,double Alpha)
```

Возвращает результат FQuat::Slerp с аргументами A, B, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3413–3416

```
3415 Возвращает FQuat::Slerp(A, B, Alpha)
```

<a id="sym-1305758"></a>

## UKismetMathLibrary::Quat_FindBetweenVectors

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3419 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Quat_FindBetweenVectors(FVector Start,FVector End)
```

Возвращает результат FQuat::FindBetweenVectors с аргументами Start, End. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3419–3422

```
3421 Возвращает FQuat::FindBetweenVectors(Start, End)
```

<a id="sym-1305759"></a>

## UKismetMathLibrary::Quat_FindBetweenNormals

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3425 · function

```
KISMET_MATH_INLINE FQuat UKismetMathLibrary::Quat_FindBetweenNormals(FVector StartNormal,FVector EndNormal)
```

Возвращает результат FQuat::FindBetweenNormals с аргументами StartNormal, EndNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3425–3428

```
3427 Возвращает FQuat::FindBetweenNormals(StartNormal, EndNormal)
```

<a id="sym-1305760"></a>

## UKismetMathLibrary::LinearColor_White

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3437 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::LinearColor_White()
```

AST · строки 3437–3440

```
3439 Возвращает FLinearColor::White
```

<a id="sym-1305761"></a>

## UKismetMathLibrary::LinearColor_Gray

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3443 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::LinearColor_Gray()
```

AST · строки 3443–3446

```
3445 Возвращает FLinearColor::Gray
```

<a id="sym-1305762"></a>

## UKismetMathLibrary::LinearColor_Black

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3449 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::LinearColor_Black()
```

AST · строки 3449–3452

```
3451 Возвращает FLinearColor::Black
```

<a id="sym-1305763"></a>

## UKismetMathLibrary::LinearColor_Red

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3455 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::LinearColor_Red()
```

AST · строки 3455–3458

```
3457 Возвращает FLinearColor::Red
```

<a id="sym-1305764"></a>

## UKismetMathLibrary::LinearColor_Green

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3461 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::LinearColor_Green()
```

AST · строки 3461–3464

```
3463 Возвращает FLinearColor::Green
```

<a id="sym-1305765"></a>

## UKismetMathLibrary::LinearColor_Blue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3467 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::LinearColor_Blue()
```

AST · строки 3467–3470

```
3469 Возвращает FLinearColor::Blue
```

<a id="sym-1305766"></a>

## UKismetMathLibrary::LinearColor_Yellow

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3473 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::LinearColor_Yellow()
```

AST · строки 3473–3476

```
3475 Возвращает FLinearColor::Yellow
```

<a id="sym-1305767"></a>

## UKismetMathLibrary::LinearColor_Transparent

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3479 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::LinearColor_Transparent()
```

AST · строки 3479–3482

```
3481 Возвращает FLinearColor::Transparent
```

<a id="sym-1305768"></a>

## UKismetMathLibrary::MakeColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3487 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::MakeColor(float R,float G,float B,float A)
```

Возвращает результат FLinearColor с аргументами R,G,B,A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3487–3490

```
3489 Возвращает FLinearColor(R,G,B,A)
```

<a id="sym-1305769"></a>

## UKismetMathLibrary::BreakColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3493 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::BreakColor(FLinearColor InColor,float & R,float & G,float & B,float & A)
```

AST · строки 3493–3499

```
3495 Записывает в R значение InColor.R
3496 Записывает в G значение InColor.G
3497 Записывает в B значение InColor.B
3498 Записывает в A значение InColor.A
```

<a id="sym-1305770"></a>

## UKismetMathLibrary::LinearColor_Set

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3502 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::LinearColor_Set(FLinearColor & InOutColor,FLinearColor InColor)
```

AST · строки 3502–3508

```
3504 Записывает в InOutColor.R значение InColor.R
3505 Записывает в InOutColor.G значение InColor.G
3506 Записывает в InOutColor.B значение InColor.B
3507 Записывает в InOutColor.A значение InColor.A
```

<a id="sym-1305771"></a>

## UKismetMathLibrary::LinearColor_SetRGBA

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3511 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::LinearColor_SetRGBA(FLinearColor & InOutColor,float R,float G,float B,float A)
```

AST · строки 3511–3517

```
3513 Записывает в InOutColor.R значение R
3514 Записывает в InOutColor.G значение G
3515 Записывает в InOutColor.B значение B
3516 Записывает в InOutColor.A значение A
```

<a id="sym-1305772"></a>

## UKismetMathLibrary::LinearColor_SetFromHSV

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3520 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::LinearColor_SetFromHSV(FLinearColor & InOutColor,float H,float S,float V,float A)
```

AST · строки 3520–3524

```
3522 Объявляет — const FLinearColor HSV(H, S, V, A);
3523 Записывает в InOutColor значение HSV.HSVToLinearRGB()
```

<a id="sym-1305773"></a>

## UKismetMathLibrary::LinearColor_SetFromSRGB

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3527 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::LinearColor_SetFromSRGB(FLinearColor & InOutColor,const FColor & InSRGB)
```

AST · строки 3527–3530

```
3529 Записывает в InOutColor значение FLinearColor::FromSRGBColor(InSRGB)
```

<a id="sym-1305774"></a>

## UKismetMathLibrary::LinearColor_SetFromPow22

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3533 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::LinearColor_SetFromPow22(FLinearColor & InOutColor,const FColor & InColor)
```

AST · строки 3533–3536

```
3535 Записывает в InOutColor значение FLinearColor::FromPow22Color(InColor)
```

<a id="sym-1305775"></a>

## UKismetMathLibrary::LinearColor_SetTemperature

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3539 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::LinearColor_SetTemperature(FLinearColor & InOutColor,float InTemperature)
```

AST · строки 3539–3542

```
3541 Записывает в InOutColor значение FLinearColor::MakeFromColorTemperature(InTemperature)
```

<a id="sym-1305776"></a>

## UKismetMathLibrary::LinearColor_SetRandomHue

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3545 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::LinearColor_SetRandomHue(FLinearColor & InOutColor)
```

AST · строки 3545–3548

```
3547 Записывает в InOutColor значение FLinearColor::MakeRandomColor()
```

<a id="sym-1305777"></a>

## UKismetMathLibrary::HSVToRGB

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3551 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::HSVToRGB(float H,float S,float V,float A)
```

AST · строки 3551–3555

```
3553 Объявляет — const FLinearColor HSV(H, S, V, A);
3554 Возвращает HSV.HSVToLinearRGB()
```

<a id="sym-1305778"></a>

## UKismetMathLibrary::LinearColor_ToRGBE

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3558 · function

```
KISMET_MATH_INLINE FColor UKismetMathLibrary::LinearColor_ToRGBE(FLinearColor InLinearColor)
```

Возвращает результат InLinearColor.ToRGBE без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3558–3561

```
3560 Возвращает InLinearColor.ToRGBE()
```

<a id="sym-1305779"></a>

## UKismetMathLibrary::Conv_LinearColorToVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3564 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::Conv_LinearColorToVector(FLinearColor InLinearColor)
```

Возвращает результат FVector с аргументами InLinearColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3564–3567

```
3566 Возвращает FVector(InLinearColor)
```

<a id="sym-1305780"></a>

## UKismetMathLibrary::Conv_LinearColorToColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3570 · function

```
KISMET_MATH_INLINE FColor UKismetMathLibrary::Conv_LinearColorToColor(FLinearColor InLinearColor,bool InUseSRGB)
```

Возвращает результат InLinearColor.ToFColor с аргументами InUseSRGB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3570–3573

```
3572 Возвращает InLinearColor.ToFColor(InUseSRGB)
```

<a id="sym-1305781"></a>

## UKismetMathLibrary::RGBToHSV

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3576 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::RGBToHSV(FLinearColor InColor,float & H,float & S,float & V,float & A)
```

AST · строки 3576–3583

```
3578 Объявляет — const FLinearColor HSV(InColor.LinearRGBToHSV());
3579 Записывает в H значение HSV.R
3580 Записывает в S значение HSV.G
3581 Записывает в V значение HSV.B
3582 Записывает в A значение HSV.A
```

<a id="sym-1305782"></a>

## UKismetMathLibrary::HSVToRGB_Vector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3586 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::HSVToRGB_Vector(FLinearColor HSV,FLinearColor & RGB)
```

AST · строки 3586–3589

```
3588 Записывает в RGB значение HSV.HSVToLinearRGB()
```

<a id="sym-1305783"></a>

## UKismetMathLibrary::HSVToRGBLinear

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3592 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::HSVToRGBLinear(FLinearColor HSV)
```

Возвращает результат HSV.HSVToLinearRGB без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3592–3595

```
3594 Возвращает HSV.HSVToLinearRGB()
```

<a id="sym-1305784"></a>

## UKismetMathLibrary::RGBToHSV_Vector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3598 · function

```
KISMET_MATH_INLINE void UKismetMathLibrary::RGBToHSV_Vector(FLinearColor RGB,FLinearColor & HSV)
```

AST · строки 3598–3601

```
3600 Записывает в HSV значение RGB.LinearRGBToHSV()
```

<a id="sym-1305785"></a>

## UKismetMathLibrary::RGBLinearToHSV

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3604 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::RGBLinearToHSV(FLinearColor RGB)
```

Возвращает результат RGB.LinearRGBToHSV без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3604–3607

```
3606 Возвращает RGB.LinearRGBToHSV()
```

<a id="sym-1305786"></a>

## UKismetMathLibrary::LinearColor_Quantize

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3610 · function

```
KISMET_MATH_INLINE FColor UKismetMathLibrary::LinearColor_Quantize(FLinearColor InColor)
```

Возвращает результат InColor.QuantizeFloor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3610–3616

```
3615 Возвращает InColor.QuantizeFloor()
```

<a id="sym-1305787"></a>

## UKismetMathLibrary::LinearColor_QuantizeRound

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3619 · function

```
KISMET_MATH_INLINE FColor UKismetMathLibrary::LinearColor_QuantizeRound(FLinearColor InColor)
```

Возвращает результат InColor.QuantizeRound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3619–3622

```
3621 Возвращает InColor.QuantizeRound()
```

<a id="sym-1305788"></a>

## UKismetMathLibrary::LinearColor_Desaturated

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3625 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::LinearColor_Desaturated(FLinearColor InColor,float InDesaturation)
```

Возвращает результат InColor.Desaturate с аргументами InDesaturation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3625–3628

```
3627 Возвращает InColor.Desaturate(InDesaturation)
```

<a id="sym-1305789"></a>

## UKismetMathLibrary::LinearColor_Distance

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3631 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::LinearColor_Distance(FLinearColor C1,FLinearColor C2)
```

Возвращает результат FLinearColor::Dist с аргументами C1, C2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3631–3634

```
3633 Возвращает FLinearColor::Dist(C1, C2)
```

<a id="sym-1305790"></a>

## UKismetMathLibrary::LinearColor_ToNewOpacity

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3637 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::LinearColor_ToNewOpacity(FLinearColor InColor,float InOpacity)
```

Возвращает результат InColor.CopyWithNewOpacity с аргументами InOpacity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3637–3640

```
3639 Возвращает InColor.CopyWithNewOpacity(InOpacity)
```

<a id="sym-1305791"></a>

## UKismetMathLibrary::LinearColor_GetLuminance

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3643 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::LinearColor_GetLuminance(FLinearColor InColor)
```

Возвращает результат InColor.GetLuminance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3643–3646

```
3645 Возвращает InColor.GetLuminance()
```

<a id="sym-1305792"></a>

## UKismetMathLibrary::LinearColor_GetMax

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3649 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::LinearColor_GetMax(FLinearColor InColor)
```

Возвращает результат InColor.GetMax без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3649–3652

```
3651 Возвращает InColor.GetMax()
```

<a id="sym-1305793"></a>

## UKismetMathLibrary::LinearColor_GetMin

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3655 · function

```
KISMET_MATH_INLINE float UKismetMathLibrary::LinearColor_GetMin(FLinearColor InColor)
```

Возвращает результат InColor.GetMin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3655–3658

```
3657 Возвращает InColor.GetMin()
```

<a id="sym-1305794"></a>

## UKismetMathLibrary::CInterpTo

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3661 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::CInterpTo(FLinearColor Current,FLinearColor Target,float DeltaTime,float InterpSpeed)
```

Возвращает результат FMath::CInterpTo с аргументами Current, Target, DeltaTime, InterpSpeed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3661–3664

```
3663 Возвращает FMath::CInterpTo(Current, Target, DeltaTime, InterpSpeed)
```

<a id="sym-1305795"></a>

## UKismetMathLibrary::LinearColorLerp

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3667 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::LinearColorLerp(FLinearColor A,FLinearColor B,float Alpha)
```

AST · строки 3667–3670

```
3669 Возвращает A + Alpha * (B - A)
```

<a id="sym-1305796"></a>

## UKismetMathLibrary::LinearColorLerpUsingHSV

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3673 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::LinearColorLerpUsingHSV(FLinearColor A,FLinearColor B,float Alpha)
```

Возвращает результат FLinearColor::LerpUsingHSV с аргументами A, B, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3673–3676

```
3675 Возвращает FLinearColor::LerpUsingHSV(A, B, Alpha)
```

<a id="sym-1305797"></a>

## UKismetMathLibrary::LinearColor_IsNearEqual

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3679 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::LinearColor_IsNearEqual(FLinearColor A,FLinearColor B,float Tolerance)
```

Возвращает результат A.Equals с аргументами B, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3679–3682

```
3681 Возвращает A.Equals(B, Tolerance)
```

<a id="sym-1305798"></a>

## UKismetMathLibrary::EqualEqual_LinearColorLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3685 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::EqualEqual_LinearColorLinearColor(FLinearColor A,FLinearColor B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 3685–3688

```
3687 Возвращает A == B
```

<a id="sym-1305799"></a>

## UKismetMathLibrary::NotEqual_LinearColorLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3691 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::NotEqual_LinearColorLinearColor(FLinearColor A,FLinearColor B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 3691–3694

```
3693 Возвращает A != B
```

<a id="sym-1305800"></a>

## UKismetMathLibrary::Add_LinearColorLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3697 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::Add_LinearColorLinearColor(FLinearColor A,FLinearColor B)
```

AST · строки 3697–3700

```
3699 Возвращает A + B
```

<a id="sym-1305801"></a>

## UKismetMathLibrary::Subtract_LinearColorLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3703 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::Subtract_LinearColorLinearColor(FLinearColor A,FLinearColor B)
```

AST · строки 3703–3706

```
3705 Возвращает A - B
```

<a id="sym-1305802"></a>

## UKismetMathLibrary::Multiply_LinearColorLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3709 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::Multiply_LinearColorLinearColor(FLinearColor A,FLinearColor B)
```

AST · строки 3709–3712

```
3711 Возвращает A * B
```

<a id="sym-1305803"></a>

## UKismetMathLibrary::Multiply_LinearColorFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3715 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::Multiply_LinearColorFloat(FLinearColor A,float B)
```

AST · строки 3715–3718

```
3717 Возвращает A * B
```

<a id="sym-1305804"></a>

## UKismetMathLibrary::Divide_LinearColorLinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3721 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::Divide_LinearColorLinearColor(FLinearColor A,FLinearColor B)
```

AST · строки 3721–3724

```
3723 Возвращает A / B
```

<a id="sym-1305805"></a>

## UKismetMathLibrary::ToHex_LinearColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3727 · function

```
KISMET_MATH_INLINE FString UKismetMathLibrary::ToHex_LinearColor(FLinearColor InColor)
```

AST · строки 3727–3730

```
3729 Возвращает InColor.ToFColor(true).ToHex()
```

<a id="sym-1305806"></a>

## UKismetMathLibrary::SelectString

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3733 · function

```
KISMET_MATH_INLINE FString UKismetMathLibrary::SelectString(const FString & A,const FString & B,bool bSelectA)
```

Выбирает возвращаемое выражение по условию bSelectA. При истинном условии вычисляется A, при ложном — B.

AST · строки 3733–3736

```
3735 Возвращает bSelectA ? A : B
```

<a id="sym-1305807"></a>

## UKismetMathLibrary::SelectText

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3739 · function

```
KISMET_MATH_INLINE FText UKismetMathLibrary::SelectText(const FText A,const FText B,bool bSelectA)
```

Выбирает возвращаемое выражение по условию bSelectA. При истинном условии вычисляется A, при ложном — B.

AST · строки 3739–3742

```
3741 Возвращает bSelectA ? A : B
```

<a id="sym-1305808"></a>

## UKismetMathLibrary::SelectName

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3745 · function

```
KISMET_MATH_INLINE FName UKismetMathLibrary::SelectName(const FName A,const FName B,bool bSelectA)
```

Выбирает возвращаемое выражение по условию bSelectA. При истинном условии вычисляется A, при ложном — B.

AST · строки 3745–3748

```
3747 Возвращает bSelectA ? A : B
```

<a id="sym-1305809"></a>

## UKismetMathLibrary::SelectInt

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3751 · function

```
KISMET_MATH_INLINE int32 UKismetMathLibrary::SelectInt(int32 A,int32 B,bool bSelectA)
```

Выбирает возвращаемое выражение по условию bSelectA. При истинном условии вычисляется A, при ложном — B.

AST · строки 3751–3754

```
3753 Возвращает bSelectA ? A : B
```

<a id="sym-1305810"></a>

## UKismetMathLibrary::SelectFloat

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3757 · function

```
KISMET_MATH_INLINE double UKismetMathLibrary::SelectFloat(double A,double B,bool bSelectA)
```

Выбирает возвращаемое выражение по условию bSelectA. При истинном условии вычисляется A, при ложном — B.

AST · строки 3757–3760

```
3759 Возвращает bSelectA ? A : B
```

<a id="sym-1305811"></a>

## UKismetMathLibrary::SelectVector

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3763 · function

```
KISMET_MATH_INLINE FVector UKismetMathLibrary::SelectVector(FVector A,FVector B,bool bSelectA)
```

Выбирает возвращаемое выражение по условию bSelectA. При истинном условии вычисляется A, при ложном — B.

AST · строки 3763–3766

```
3765 Возвращает bSelectA ? A : B
```

<a id="sym-1305812"></a>

## UKismetMathLibrary::SelectRotator

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3769 · function

```
KISMET_MATH_INLINE FRotator UKismetMathLibrary::SelectRotator(FRotator A,FRotator B,bool bSelectA)
```

Выбирает возвращаемое выражение по условию bSelectA. При истинном условии вычисляется A, при ложном — B.

AST · строки 3769–3772

```
3771 Возвращает bSelectA ? A : B
```

<a id="sym-1305813"></a>

## UKismetMathLibrary::SelectColor

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3775 · function

```
KISMET_MATH_INLINE FLinearColor UKismetMathLibrary::SelectColor(FLinearColor A,FLinearColor B,bool bSelectA)
```

Выбирает возвращаемое выражение по условию bSelectA. При истинном условии вычисляется A, при ложном — B.

AST · строки 3775–3778

```
3777 Возвращает bSelectA ? A : B
```

<a id="sym-1305814"></a>

## UKismetMathLibrary::SelectTransform

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3781 · function

```
KISMET_MATH_INLINE FTransform UKismetMathLibrary::SelectTransform(const FTransform & A,const FTransform & B,bool bSelectA)
```

Выбирает возвращаемое выражение по условию bSelectA. При истинном условии вычисляется A, при ложном — B.

AST · строки 3781–3784

```
3783 Возвращает bSelectA ? A : B
```

<a id="sym-1305815"></a>

## UKismetMathLibrary::SelectObject

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3787 · function

```
KISMET_MATH_INLINE UObject * UKismetMathLibrary::SelectObject(UObject * A,UObject * B,bool bSelectA)
```

Выбирает возвращаемое выражение по условию bSelectA. При истинном условии вычисляется A, при ложном — B.

AST · строки 3787–3790

```
3789 Возвращает bSelectA ? A : B
```

<a id="sym-1305816"></a>

## UKismetMathLibrary::SelectClass

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3793 · function

```
KISMET_MATH_INLINE UClass * UKismetMathLibrary::SelectClass(UClass * A,UClass * B,bool bSelectA)
```

Выбирает возвращаемое выражение по условию bSelectA. При истинном условии вычисляется A, при ложном — B.

AST · строки 3793–3796

```
3795 Возвращает bSelectA ? A : B
```

<a id="sym-1305817"></a>

## UKismetMathLibrary::PointsAreCoplanar

Source/Runtime/Engine/Classes/Kismet/KismetMathLibrary.inl, строка 3799 · function

```
KISMET_MATH_INLINE bool UKismetMathLibrary::PointsAreCoplanar(const TArray<FVector> & Points,float Tolerance)
```

Возвращает результат FMath::PointsAreCoplanar с аргументами Points, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3799–3802

```
3801 Возвращает FMath::PointsAreCoplanar(Points, Tolerance)
```

<a id="sym-1305818"></a>

## UKismetNodeHelperLibrary::BitIsMarked

Source/Runtime/Engine/Classes/Kismet/KismetNodeHelperLibrary.h, строка 30 · prototype

```
bool UKismetNodeHelperLibrary::BitIsMarked(int32 Data,int32 Index)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330457)

Комментарий исходника

```
Returns whether the bit at index "Index" is set or not in the data

@param Data - The integer containing the bits that are being tested against
@param Index - The bit index into the Data that we are inquiring
@return  - Whether the bit at index "Index" is set or not
```

<a id="sym-1305819"></a>

## UKismetNodeHelperLibrary::MarkBit

Source/Runtime/Engine/Classes/Kismet/KismetNodeHelperLibrary.h, строка 39 · prototype

```
void UKismetNodeHelperLibrary::MarkBit(int32 & Data,int32 Index)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330458)

Комментарий исходника

```
Sets the bit at index "Index" in the data

@param Data - The integer containing the bits that are being set
@param Index - The bit index into the Data that we are setting
```

<a id="sym-1305820"></a>

## UKismetNodeHelperLibrary::ClearBit

Source/Runtime/Engine/Classes/Kismet/KismetNodeHelperLibrary.h, строка 48 · prototype

```
void UKismetNodeHelperLibrary::ClearBit(int32 & Data,int32 Index)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330459)

Комментарий исходника

```
Clears the bit at index "Index" in the data

@param Data - The integer containing the bits that are being cleared
@param Index - The bit index into the Data that we are clearing
```

<a id="sym-1305821"></a>

## UKismetNodeHelperLibrary::ClearAllBits

Source/Runtime/Engine/Classes/Kismet/KismetNodeHelperLibrary.h, строка 56 · prototype

```
void UKismetNodeHelperLibrary::ClearAllBits(int32 & Data)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330460)

Комментарий исходника

```
Clears all of the bit in the data

@param Data - The integer containing the bits that are being cleared
```

<a id="sym-1305822"></a>

## UKismetNodeHelperLibrary::HasUnmarkedBit

Source/Runtime/Engine/Classes/Kismet/KismetNodeHelperLibrary.h, строка 66 · prototype

```
bool UKismetNodeHelperLibrary::HasUnmarkedBit(int32 Data,int32 NumBits)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330461)

Комментарий исходника

```
Returns whether there exists an unmarked bit in the data

@param Data - The data being tested against
@param NumBits - The logical number of bits we want to track
@return - Whether there is a bit not marked in the data
```

<a id="sym-1305823"></a>

## UKismetNodeHelperLibrary::HasMarkedBit

Source/Runtime/Engine/Classes/Kismet/KismetNodeHelperLibrary.h, строка 76 · prototype

```
bool UKismetNodeHelperLibrary::HasMarkedBit(int32 Data,int32 NumBits)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330462)

Комментарий исходника

```
Returns whether there exists a marked bit in the data

@param Data - The data being tested against
@param NumBits - The logical number of bits we want to track
@return - Whether there is a bit marked in the data
```

<a id="sym-1305824"></a>

## UKismetNodeHelperLibrary::GetUnmarkedBit

Source/Runtime/Engine/Classes/Kismet/KismetNodeHelperLibrary.h, строка 88 · prototype

```
int32 UKismetNodeHelperLibrary::GetUnmarkedBit(int32 Data,int32 StartIdx,int32 NumBits,bool bRandom)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330463)

Комментарий исходника

```
Gets an already unmarked bit and returns the bit index selected

@param Data - The integer containing the bits that are being set
@param StartIdx - The index to start with when determining the selection'
@param NumBits - The logical number of bits we want to track
@param bRandom - Whether to select a random index or not
@return - The index that was selected (returns INDEX_NONE if there was no unmarked bits to choose from)
```

<a id="sym-1305825"></a>

## UKismetNodeHelperLibrary::GetRandomUnmarkedBit

Source/Runtime/Engine/Classes/Kismet/KismetNodeHelperLibrary.h, строка 98 · prototype

```
int32 UKismetNodeHelperLibrary::GetRandomUnmarkedBit(int32 Data,int32 StartIdx,int32 NumBits)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330464)

Комментарий исходника

```
Gets a random not already marked bit and returns the bit index selected

@param Data - The integer containing the bits that are being set
@param NumBits - The logical number of bits we want to track
@return - The index that was selected (returns INDEX_NONE if there was no unmarked bits to choose from)
```

<a id="sym-1305826"></a>

## UKismetNodeHelperLibrary::GetFirstUnmarkedBit

Source/Runtime/Engine/Classes/Kismet/KismetNodeHelperLibrary.h, строка 109 · prototype

```
int32 UKismetNodeHelperLibrary::GetFirstUnmarkedBit(int32 Data,int32 StartIdx,int32 NumBits)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330465)

Комментарий исходника

```
Gets the first index not already marked starting from a specific index and returns the bit index selected

@param Data - The integer containing the bits that are being set
@param StartIdx - The index to start looking for an available index from
@param NumBits - The logical number of bits we want to track
@return - The index that was selected (returns INDEX_NONE if there was no unmarked bits to choose from)
```

<a id="sym-1305827"></a>

## UKismetNodeHelperLibrary::GetEnumeratorName

Source/Runtime/Engine/Classes/Kismet/KismetNodeHelperLibrary.h, строка 121 · prototype

```
FName UKismetNodeHelperLibrary::GetEnumeratorName(const UEnum * Enum,uint8 EnumeratorValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330466)

Комментарий исходника

```
Gets enumerator name.

@param Enum - Enumeration
@param EnumeratorValue - Value of searched enumeration
@return - name of the searched enumerator, or NAME_None
```

<a id="sym-1305828"></a>

## UKismetNodeHelperLibrary::GetEnumeratorUserFriendlyName

Source/Runtime/Engine/Classes/Kismet/KismetNodeHelperLibrary.h, строка 131 · prototype

```
FString UKismetNodeHelperLibrary::GetEnumeratorUserFriendlyName(const UEnum * Enum,uint8 EnumeratorValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330467)

Комментарий исходника

```
Gets enumerator name as FString. Use DeisplayName when possible.

@param Enum - Enumeration
@param EnumeratorValue - Value of searched enumeration
@return - name of the searched enumerator, or NAME_None
```

<a id="sym-1305829"></a>

## UKismetNodeHelperLibrary::GetValidValue

Source/Runtime/Engine/Classes/Kismet/KismetNodeHelperLibrary.h, строка 139 · prototype

```
uint8 UKismetNodeHelperLibrary::GetValidValue(const UEnum * Enum,uint8 EnumeratorValue)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330468)

Комментарий исходника

```
@param Enum - Enumeration
@param EnumeratorIndex - Input value
@return - if EnumeratorIndex is valid return EnumeratorIndex, otherwise return MAX value of Enum
```

<a id="sym-1305830"></a>

## UKismetNodeHelperLibrary::GetEnumeratorValueFromIndex

Source/Runtime/Engine/Classes/Kismet/KismetNodeHelperLibrary.h, строка 147 · prototype

```
uint8 UKismetNodeHelperLibrary::GetEnumeratorValueFromIndex(const UEnum * Enum,uint8 EnumeratorIndex)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330469)

Комментарий исходника

```
@param Enum - Enumeration
@param EnumeratorIndex - Input index
@return - The value of the enumerator, or INDEX_NONE
```

<a id="sym-1305831"></a>

## FDrawToRenderTargetContext::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 22 · prototype

```
FDrawToRenderTargetContext::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1305832"></a>

## UKismetRenderingLibrary::ClearRenderTarget2D

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 42 · prototype

```
void UKismetRenderingLibrary::ClearRenderTarget2D(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,FLinearColor ClearColor=FLinearColor (0,0,0,1))
```

[Разбор связанной реализации](symbols-1331.md#sym-1330471)

Комментарий исходника

```
Clears the specified render target with the given ClearColor.
```

<a id="sym-1305833"></a>

## UKismetRenderingLibrary::CreateRenderTarget2D

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 48 · prototype

```
UTextureRenderTarget2D * UKismetRenderingLibrary::CreateRenderTarget2D(UObject * WorldContextObject,int32 Width=256,int32 Height=256,ETextureRenderTargetFormat Format=RTF_RGBA16f,FLinearColor ClearColor=FLinearColor::Black,bool bAutoGenerateMipMaps=false,bool bSupportUAVs=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330473)

Комментарий исходника

```
Creates a new render target and initializes it to the specified dimensions
```

<a id="sym-1305834"></a>

## UKismetRenderingLibrary::CreateRenderTarget2DArray

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 54 · prototype

```
UTextureRenderTarget2DArray * UKismetRenderingLibrary::CreateRenderTarget2DArray(UObject * WorldContextObject,int32 Width=256,int32 Height=256,int32 Slices=1,ETextureRenderTargetFormat Format=RTF_RGBA16f,FLinearColor ClearColor=FLinearColor::Black,bool bAutoGenerateMipMaps=false,bool bSupportUAVs=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330474)

Комментарий исходника

```
Creates a new render target array and initializes it to the specified dimensions
```

<a id="sym-1305835"></a>

## UKismetRenderingLibrary::CreateRenderTargetVolume

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 60 · prototype

```
UTextureRenderTargetVolume * UKismetRenderingLibrary::CreateRenderTargetVolume(UObject * WorldContextObject,int32 Width=16,int32 Height=16,int32 Depth=16,ETextureRenderTargetFormat Format=RTF_RGBA16f,FLinearColor ClearColor=FLinearColor::Black,bool bAutoGenerateMipMaps=false,bool bSupportUAVs=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330475)

Комментарий исходника

```
Creates a new volume render target and initializes it to the specified dimensions
```

<a id="sym-1305836"></a>

## UKismetRenderingLibrary::ReleaseRenderTarget2D

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 67 · prototype

```
void UKismetRenderingLibrary::ReleaseRenderTarget2D(UTextureRenderTarget2D * TextureRenderTarget)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330476)

Комментарий исходника

```
Manually releases GPU resources of a render target. This is useful for blueprint creating a lot of render target that would
normally be released too late by the garbage collector that can be problematic on platforms that have tight GPU memory constrains.
```

<a id="sym-1305837"></a>

## UKismetRenderingLibrary::ResizeRenderTarget2D

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 74 · prototype

```
void UKismetRenderingLibrary::ResizeRenderTarget2D(UTextureRenderTarget2D * TextureRenderTarget,int32 Width=256,int32 Height=256)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330477)

Комментарий исходника

```
Changes the resolution of a render target. This is useful for when you need to resize the game viewport or change the in-game resolution during runtime
and thus need to update the sizes of all the render targets in the game accordingly.
```

<a id="sym-1305838"></a>

## UKismetRenderingLibrary::DrawMaterialToRenderTarget

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 82 · prototype

```
void UKismetRenderingLibrary::DrawMaterialToRenderTarget(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330478)

Комментарий исходника

```
Renders a quad with the material applied to the specified render target.   
This sets the render target even if it is already set, which is an expensive operation. 
Use BeginDrawCanvasToRenderTarget / EndDrawCanvasToRenderTarget instead if rendering multiple primitives to the same render target.
```

<a id="sym-1305839"></a>

## UKismetRenderingLibrary::RenderTargetCreateStaticTexture2DEditorOnly

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 89 · prototype

```
UTexture2D * UKismetRenderingLibrary::RenderTargetCreateStaticTexture2DEditorOnly(UTextureRenderTarget2D * RenderTarget,FString Name="Texture",enum TextureCompressionSettings CompressionSettings=TC_Default,enum TextureMipGenSettings MipSettings=TMGS_FromTextureGroup)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330493)

Комментарий исходника

```
Creates a new Static Texture from a Render Target 2D.
Only works in the editor
```

<a id="sym-1305840"></a>

## UKismetRenderingLibrary::RenderTargetCreateStaticTexture2DArrayEditorOnly

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 96 · prototype

```
UTexture2DArray * UKismetRenderingLibrary::RenderTargetCreateStaticTexture2DArrayEditorOnly(UTextureRenderTarget2DArray * RenderTarget,FString Name="Texture",enum TextureCompressionSettings CompressionSettings=TC_Default,enum TextureMipGenSettings MipSettings=TMGS_FromTextureGroup)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330494)

Комментарий исходника

```
Creates a new Static Texture 2D Array from a Render Target 2D Array.
Only works in the editor
```

<a id="sym-1305841"></a>

## UKismetRenderingLibrary::RenderTargetCreateStaticTextureCubeEditorOnly

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 103 · prototype

```
UTextureCube * UKismetRenderingLibrary::RenderTargetCreateStaticTextureCubeEditorOnly(UTextureRenderTargetCube * RenderTarget,FString Name="Texture",enum TextureCompressionSettings CompressionSettings=TC_Default,enum TextureMipGenSettings MipSettings=TMGS_FromTextureGroup)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330495)

Комментарий исходника

```
Creates a new Static Texture Cube from a Render Target Cube.
Only works in the editor
```

<a id="sym-1305842"></a>

## UKismetRenderingLibrary::RenderTargetCreateStaticVolumeTextureEditorOnly

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 110 · prototype

```
UVolumeTexture * UKismetRenderingLibrary::RenderTargetCreateStaticVolumeTextureEditorOnly(UTextureRenderTargetVolume * RenderTarget,FString Name="Texture",enum TextureCompressionSettings CompressionSettings=TC_Default,enum TextureMipGenSettings MipSettings=TMGS_FromTextureGroup)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330496)

Комментарий исходника

```
Creates a new Static Volume Texture from a Render Target Volume.
Only works in the editor
```

<a id="sym-1305843"></a>

## UKismetRenderingLibrary::ConvertRenderTargetToTexture2DEditorOnly

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 117 · prototype

```
void UKismetRenderingLibrary::ConvertRenderTargetToTexture2DEditorOnly(UObject * WorldContextObject,UTextureRenderTarget2D * RenderTarget,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330497)

Комментарий исходника

```
Copies the contents of a UTextureRenderTarget2D to a UTexture2D
Only works in the editor
```

<a id="sym-1305844"></a>

## UKismetRenderingLibrary::ConvertRenderTargetToTexture2DArrayEditorOnly

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 124 · prototype

```
void UKismetRenderingLibrary::ConvertRenderTargetToTexture2DArrayEditorOnly(UObject * WorldContextObject,UTextureRenderTarget2DArray * RenderTarget,UTexture2DArray * Texture)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330498)

Комментарий исходника

```
Copies the contents of a UTextureRenderTarget2DArray to a UTexture2DArray
Only works in the editor
```

<a id="sym-1305845"></a>

## UKismetRenderingLibrary::ConvertRenderTargetToTextureCubeEditorOnly

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 131 · prototype

```
void UKismetRenderingLibrary::ConvertRenderTargetToTextureCubeEditorOnly(UObject * WorldContextObject,UTextureRenderTargetCube * RenderTarget,UTextureCube * Texture)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330499)

Комментарий исходника

```
Copies the contents of a UTextureRenderTargetCube to a UTextureCube
Only works in the editor
```

<a id="sym-1305846"></a>

## UKismetRenderingLibrary::ConvertRenderTargetToTextureVolumeEditorOnly

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 138 · prototype

```
void UKismetRenderingLibrary::ConvertRenderTargetToTextureVolumeEditorOnly(UObject * WorldContextObject,UTextureRenderTargetVolume * RenderTarget,UVolumeTexture * Texture)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330500)

Комментарий исходника

```
Copies the contents of a UTextureRenderTargetVolume to a UVolumeTexture
Only works in the editor
```

<a id="sym-1305847"></a>

## UKismetRenderingLibrary::ExportRenderTarget

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 144 · prototype

```
void UKismetRenderingLibrary::ExportRenderTarget(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,const FString & FilePath,const FString & FileName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330480)

Комментарий исходника

```
Exports a render target as a HDR or PNG image onto the disk (depending on the format of the render target)
```

<a id="sym-1305848"></a>

## UKismetRenderingLibrary::ReadRenderTargetPixel

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 152 · prototype

```
FColor UKismetRenderingLibrary::ReadRenderTargetPixel(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330483)

Комментарий исходника

```
Incredibly inefficient and slow operation! Read a value as sRGB color from a render target using integer pixel coordinates.
LDR render targets are assumed to be in sRGB space. HDR ones are assumed to be in linear space.
Result is 8-bit per channel [0,255] BGRA in sRGB space.
```

<a id="sym-1305849"></a>

## UKismetRenderingLibrary::ReadRenderTargetUV

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 160 · prototype

```
FColor UKismetRenderingLibrary::ReadRenderTargetUV(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,float U,float V)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330482)

Комментарий исходника

```
Incredibly inefficient and slow operation! Read a value as sRGB color from a render target using UV [0,1]x[0,1] coordinates.
LDR render targets are assumed to be in sRGB space. HDR ones are assumed to be in linear space.
Result is 8-bit per channel [0,255] BGRA in sRGB space.
```

<a id="sym-1305850"></a>

## UKismetRenderingLibrary::ReadRenderTarget

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 168 · prototype

```
bool UKismetRenderingLibrary::ReadRenderTarget(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,TArray<FColor> & OutSamples,bool bNormalize=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330484)

Комментарий исходника

```
Incredibly inefficient and slow operation! Reads entire render target as sRGB color and returns a linear array of sRGB colors.
LDR render targets are assumed to be in sRGB space. HDR ones are assumed to be in linear space.
Result whether the operation succeeded.  If successful, OutSamples will an entry per pixel, where each is 8-bit per channel [0,255] BGRA in sRGB space.
```

<a id="sym-1305851"></a>

## UKismetRenderingLibrary::ReadRenderTargetRawPixel

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 174 · prototype

```
FLinearColor UKismetRenderingLibrary::ReadRenderTargetRawPixel(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,int32 X,int32 Y,bool bNormalize=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330485)

Комментарий исходника

```
Incredibly inefficient and slow operation! Read a value as-is from a render target using integer pixel coordinates.
```

<a id="sym-1305852"></a>

## UKismetRenderingLibrary::ReadRenderTargetRawPixelArea

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 180 · prototype

```
TArray<FLinearColor> UKismetRenderingLibrary::ReadRenderTargetRawPixelArea(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,int32 MinX,int32 MinY,int32 MaxX,int32 MaxY,bool bNormalize=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330486)

Комментарий исходника

```
Incredibly inefficient and slow operation! Read an area of values as-is from a render target using a rectangle defined by integer pixel coordinates.
```

<a id="sym-1305853"></a>

## UKismetRenderingLibrary::ReadRenderTargetRawUV

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 186 · prototype

```
FLinearColor UKismetRenderingLibrary::ReadRenderTargetRawUV(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,float U,float V,bool bNormalize=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330487)

Комментарий исходника

```
Incredibly inefficient and slow operation! Read a value as-is from a render target using UV [0,1]x[0,1] coordinates.
```

<a id="sym-1305854"></a>

## UKismetRenderingLibrary::ReadRenderTargetRaw

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 192 · prototype

```
bool UKismetRenderingLibrary::ReadRenderTargetRaw(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,TArray<FLinearColor> & OutLinearSamples,bool bNormalize=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330488)

Комментарий исходника

```
Incredibly inefficient and slow operation! Read entire texture as-is from a render target.
```

<a id="sym-1305855"></a>

## UKismetRenderingLibrary::ReadRenderTargetRawUVArea

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 198 · prototype

```
TArray<FLinearColor> UKismetRenderingLibrary::ReadRenderTargetRawUVArea(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,FBox2D Area,bool bNormalize=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330489)

Комментарий исходника

```
Incredibly inefficient and slow operation! Read an area of values as-is from a render target using a rectangle defined by UV [0,1]x[0,1] coordinates.
```

<a id="sym-1305856"></a>

## UKismetRenderingLibrary::ExportTexture2D

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 204 · prototype

```
void UKismetRenderingLibrary::ExportTexture2D(UObject * WorldContextObject,UTexture2D * Texture,const FString & FilePath,const FString & FileName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330501)

Комментарий исходника

```
Exports a Texture2D as a HDR image onto the disk.
```

<a id="sym-1305857"></a>

## UKismetRenderingLibrary::ImportFileAsTexture2D

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 210 · prototype

```
UTexture2D * UKismetRenderingLibrary::ImportFileAsTexture2D(UObject * WorldContextObject,const FString & Filename)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330502)

Комментарий исходника

```
Imports a texture file from disk and creates Texture2D from it.
```

<a id="sym-1305858"></a>

## UKismetRenderingLibrary::ImportBufferAsTexture2D

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 216 · prototype

```
UTexture2D * UKismetRenderingLibrary::ImportBufferAsTexture2D(UObject * WorldContextObject,const TArray<uint8> & Buffer)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330503)

Комментарий исходника

```
Imports a texture from a buffer and creates Texture2D from it.
```

<a id="sym-1305859"></a>

## UKismetRenderingLibrary::BeginDrawCanvasToRenderTarget

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 224 · prototype

```
void UKismetRenderingLibrary::BeginDrawCanvasToRenderTarget(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,UCanvas * & Canvas,FVector2D & Size,FDrawToRenderTargetContext & Context)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330504)

Комментарий исходника

```
Returns a Canvas object that can be used to draw to the specified render target.
Canvas has functions like DrawMaterial with size parameters that can be used to draw to a specific area of a render target.
Be sure to call EndDrawCanvasToRenderTarget to complete the rendering!
```

<a id="sym-1305860"></a>

## UKismetRenderingLibrary::EndDrawCanvasToRenderTarget

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 230 · prototype

```
void UKismetRenderingLibrary::EndDrawCanvasToRenderTarget(UObject * WorldContextObject,const FDrawToRenderTargetContext & Context)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330506)

Комментарий исходника

```
Must be paired with a BeginDrawCanvasToRenderTarget to complete rendering to a render target.
```

<a id="sym-1305861"></a>

## UKismetRenderingLibrary::MakeSkinWeightInfo

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 234 · prototype

```
FSkelMeshSkinWeightInfo UKismetRenderingLibrary::MakeSkinWeightInfo(int32 Bone0,uint8 Weight0,int32 Bone1,uint8 Weight1,int32 Bone2,uint8 Weight2,int32 Bone3,uint8 Weight3)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330508)

Комментарий исходника

```
Create FSkelMeshSkinWeightInfo
```

<a id="sym-1305862"></a>

## UKismetRenderingLibrary::BreakSkinWeightInfo

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 238 · prototype

```
void UKismetRenderingLibrary::BreakSkinWeightInfo(FSkelMeshSkinWeightInfo InWeight,int32 & Bone0,uint8 & Weight0,int32 & Bone1,uint8 & Weight1,int32 & Bone2,uint8 & Weight2,int32 & Bone3,uint8 & Weight3)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330509)

Комментарий исходника

```
Break FSkelMeshSkinWeightInfo
```

<a id="sym-1305863"></a>

## UKismetRenderingLibrary::SetCastInsetShadowForAllAttachments

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 244 · prototype

```
void UKismetRenderingLibrary::SetCastInsetShadowForAllAttachments(UPrimitiveComponent * PrimitiveComponent,bool bCastInsetShadow,bool bLightAttachmentsAsGroup)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330510)

Комментарий исходника

```
Set the inset shadow casting state of the given component and all its child attachments. 
Also choose if all attachments should be grouped for the inset shadow rendering. If enabled, one depth target will be shared for all attachments.
```

<a id="sym-1305864"></a>

## UKismetRenderingLibrary::CalculateProjectionMatrix

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 248 · prototype

```
FMatrix UKismetRenderingLibrary::CalculateProjectionMatrix(const FMinimalViewInfo & MinimalViewInfo)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330511)

Комментарий исходника

```
Calculates the projection matrix using this view info's aspect ratio (regardless of bConstrainAspectRatio)
```

<a id="sym-1305865"></a>

## UKismetRenderingLibrary::EnablePathTracing

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 254 · prototype

```
void UKismetRenderingLibrary::EnablePathTracing(bool bEnablePathTracer)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330512)

Комментарий исходника

```
Enables or disables the path tracer for the current Game Viewport.
This command is equivalent to setting ShowFlag.PathTracing, but is accessible even from shipping builds.
```

<a id="sym-1305866"></a>

## UKismetRenderingLibrary::RefreshPathTracingOutput

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 260 · prototype

```
void UKismetRenderingLibrary::RefreshPathTracingOutput()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330513)

Комментарий исходника

```
Forces the path tracer to restart sample accumulation.
This can be used to force the path tracer to compute a new frame in situations where it can not detect a change in the scene automatically.
```

<a id="sym-1305867"></a>

## UKismetRenderingLibrary::NumPrecompilingPSOsRemaining

Source/Runtime/Engine/Classes/Kismet/KismetRenderingLibrary.h, строка 264 · prototype

```
int32 UKismetRenderingLibrary::NumPrecompilingPSOsRemaining()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330514)

Комментарий исходника

```
Returns the number of active PSO precompilation tasks which are still running - can be used to extend loading screens to wait for PSO precaching to be finished
```

<a id="sym-1305868"></a>

## UKismetStringLibrary::Conv_DoubleToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 17 · prototype

```
FString UKismetStringLibrary::Conv_DoubleToString(double InDouble)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330523)

Комментарий исходника

```
Converts a double value to a string
```

<a id="sym-1305869"></a>

## UKismetStringLibrary::Conv_IntToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 21 · prototype

```
FString UKismetStringLibrary::Conv_IntToString(int32 InInt)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330524)

Комментарий исходника

```
Converts an integer value to a string
```

<a id="sym-1305870"></a>

## UKismetStringLibrary::Conv_Int64ToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 25 · prototype

```
FString UKismetStringLibrary::Conv_Int64ToString(int64 InInt)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330525)

Комментарий исходника

```
Converts an 64-bit integer value to a string
```

<a id="sym-1305871"></a>

## UKismetStringLibrary::Conv_ByteToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 29 · prototype

```
FString UKismetStringLibrary::Conv_ByteToString(uint8 InByte)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330526)

Комментарий исходника

```
Converts a byte value to a string
```

<a id="sym-1305872"></a>

## UKismetStringLibrary::Conv_BoolToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 33 · prototype

```
FString UKismetStringLibrary::Conv_BoolToString(bool InBool)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330527)

Комментарий исходника

```
Converts a boolean value to a string, either 'true' or 'false'
```

<a id="sym-1305873"></a>

## UKismetStringLibrary::Conv_VectorToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 37 · prototype

```
FString UKismetStringLibrary::Conv_VectorToString(FVector InVec)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330528)

Комментарий исходника

```
Converts a vector value to a string, in the form 'X= Y= Z='
```

<a id="sym-1305874"></a>

## UKismetStringLibrary::Conv_Vector3fToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 41 · prototype

```
FString UKismetStringLibrary::Conv_Vector3fToString(FVector3f InVec)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330529)

Комментарий исходника

```
Converts a float vector value to a string, in the form 'X= Y= Z='
```

<a id="sym-1305875"></a>

## UKismetStringLibrary::Conv_IntVectorToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 45 · prototype

```
FString UKismetStringLibrary::Conv_IntVectorToString(FIntVector InIntVec)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330530)

Комментарий исходника

```
Converts an IntVector value to a string, in the form 'X= Y= Z='
```

<a id="sym-1305876"></a>

## UKismetStringLibrary::Conv_IntVector2ToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 49 · prototype

```
FString UKismetStringLibrary::Conv_IntVector2ToString(FIntVector2 InIntVec2)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330531)

Комментарий исходника

```
Converts an IntVector2 value to a string, in the form 'X= Y='
```

<a id="sym-1305877"></a>

## UKismetStringLibrary::Conv_IntPointToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 53 · prototype

```
FString UKismetStringLibrary::Conv_IntPointToString(FIntPoint InIntPoint)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330532)

Комментарий исходника

```
Converts an IntPoint value to a string, in the form 'X= Y='
```

<a id="sym-1305878"></a>

## UKismetStringLibrary::Conv_Vector2dToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 57 · prototype

```
FString UKismetStringLibrary::Conv_Vector2dToString(FVector2D InVec)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330533)

Комментарий исходника

```
Converts a vector2d value to a string, in the form 'X= Y='
```

<a id="sym-1305879"></a>

## UKismetStringLibrary::Conv_RotatorToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 61 · prototype

```
FString UKismetStringLibrary::Conv_RotatorToString(FRotator InRot)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330534)

Комментарий исходника

```
Converts a rotator value to a string, in the form 'P= Y= R='
```

<a id="sym-1305880"></a>

## UKismetStringLibrary::Conv_TransformToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 65 · prototype

```
FString UKismetStringLibrary::Conv_TransformToString(const FTransform & InTrans)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330535)

Комментарий исходника

```
Converts a transform value to a string, in the form 'Translation: X= Y= Z= Rotation: P= Y= R= Scale: X= Y= Z='
```

<a id="sym-1305881"></a>

## UKismetStringLibrary::Conv_ObjectToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 69 · prototype

```
FString UKismetStringLibrary::Conv_ObjectToString(class UObject * InObj)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330536)

Комментарий исходника

```
Converts a UObject value to a string by calling the object's GetName method
```

<a id="sym-1305882"></a>

## UKismetStringLibrary::Conv_BoxToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 73 · prototype

```
FString UKismetStringLibrary::Conv_BoxToString(const FBox & Box)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330537)

Комментарий исходника

```
Converts a FBox value to a string
```

<a id="sym-1305883"></a>

## UKismetStringLibrary::Conv_BoxCenterAndExtentsToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 77 · prototype

```
FString UKismetStringLibrary::Conv_BoxCenterAndExtentsToString(const FBox & Box)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330538)

Комментарий исходника

```
Converts a FBox value to a string of its Center and Extents values.
```

<a id="sym-1305884"></a>

## UKismetStringLibrary::Conv_InputDeviceIdToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 81 · prototype

```
FString UKismetStringLibrary::Conv_InputDeviceIdToString(FInputDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330539)

Комментарий исходника

```
Converts a InputDeviceId value to a string
```

<a id="sym-1305885"></a>

## UKismetStringLibrary::Conv_PlatformUserIdToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 85 · prototype

```
FString UKismetStringLibrary::Conv_PlatformUserIdToString(FPlatformUserId InPlatformUserId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330540)

Комментарий исходника

```
Converts a PlatformUserId value to a string
```

<a id="sym-1305886"></a>

## UKismetStringLibrary::Conv_ColorToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 89 · prototype

```
FString UKismetStringLibrary::Conv_ColorToString(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330541)

Комментарий исходника

```
Converts a linear color value to a string, in the form '(R=,G=,B=,A=)'
```

<a id="sym-1305887"></a>

## UKismetStringLibrary::Conv_NameToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 93 · prototype

```
FString UKismetStringLibrary::Conv_NameToString(FName InName)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330542)

Комментарий исходника

```
Converts a name value to a string
```

<a id="sym-1305888"></a>

## UKismetStringLibrary::Conv_MatrixToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 97 · prototype

```
FString UKismetStringLibrary::Conv_MatrixToString(const FMatrix & InMatrix)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330543)

Комментарий исходника

```
Converts a name value to a string
```

<a id="sym-1305889"></a>

## UKismetStringLibrary::Conv_StringToName

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 101 · prototype

```
FName UKismetStringLibrary::Conv_StringToName(const FString & InString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330544)

Комментарий исходника

```
Converts a string to a name value
```

<a id="sym-1305890"></a>

## UKismetStringLibrary::Conv_StringToInt

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 105 · prototype

```
int32 UKismetStringLibrary::Conv_StringToInt(const FString & InString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330545)

Комментарий исходника

```
Converts a string to a int value
```

<a id="sym-1305891"></a>

## UKismetStringLibrary::Conv_StringToInt64

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 109 · prototype

```
int64 UKismetStringLibrary::Conv_StringToInt64(const FString & InString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330546)

Комментарий исходника

```
Converts a string to a int value
```

<a id="sym-1305892"></a>

## UKismetStringLibrary::Conv_StringToDouble

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 113 · prototype

```
double UKismetStringLibrary::Conv_StringToDouble(const FString & InString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330547)

Комментарий исходника

```
Converts a string to a double value
```

<a id="sym-1305893"></a>

## UKismetStringLibrary::Conv_StringToVector

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 117 · prototype

```
void UKismetStringLibrary::Conv_StringToVector(const FString & InString,FVector & OutConvertedVector,bool & OutIsValid)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330548)

Комментарий исходника

```
Convert String Back To Vector. IsValid indicates whether or not the string could be successfully converted.
```

<a id="sym-1305894"></a>

## UKismetStringLibrary::Conv_StringToVector3f

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 121 · prototype

```
void UKismetStringLibrary::Conv_StringToVector3f(const FString & InString,FVector3f & OutConvertedVector,bool & OutIsValid)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330549)

Комментарий исходника

```
Convert String Back To Float Vector. IsValid indicates whether or not the string could be successfully converted.
```

<a id="sym-1305895"></a>

## UKismetStringLibrary::Conv_StringToVector2D

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 125 · prototype

```
void UKismetStringLibrary::Conv_StringToVector2D(const FString & InString,FVector2D & OutConvertedVector2D,bool & OutIsValid)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330550)

Комментарий исходника

```
Convert String Back To Vector2D. IsValid indicates whether or not the string could be successfully converted.
```

<a id="sym-1305896"></a>

## UKismetStringLibrary::Conv_StringToRotator

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 129 · prototype

```
void UKismetStringLibrary::Conv_StringToRotator(const FString & InString,FRotator & OutConvertedRotator,bool & OutIsValid)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330551)

Комментарий исходника

```
Convert String Back To Rotator. IsValid indicates whether or not the string could be successfully converted.
```

<a id="sym-1305897"></a>

## UKismetStringLibrary::Conv_StringToColor

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 133 · prototype

```
void UKismetStringLibrary::Conv_StringToColor(const FString & InString,FLinearColor & OutConvertedColor,bool & OutIsValid)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330552)

Комментарий исходника

```
Convert String Back To Color. IsValid indicates whether or not the string could be successfully converted.
```

<a id="sym-1305898"></a>

## UKismetStringLibrary::BuildString_Double

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 144 · prototype

```
FString UKismetStringLibrary::BuildString_Double(const FString & AppendTo,const FString & Prefix,double InDouble,const FString & Suffix)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330553)

Комментарий исходника

```
Converts a double->string, create a new string in the form AppendTo+Prefix+InDouble+Suffix
@param AppendTo - An existing string to use as the start of the conversion string
@param Prefix - A string to use as a prefix, after the AppendTo string
@param InDouble - The double value to convert
@param Suffix - A suffix to append to the end of the conversion string
@return A new string built from the passed parameters
```

<a id="sym-1305899"></a>

## UKismetStringLibrary::BuildString_Int

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 155 · prototype

```
FString UKismetStringLibrary::BuildString_Int(const FString & AppendTo,const FString & Prefix,int32 InInt,const FString & Suffix)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330554)

Комментарий исходника

```
Converts a int->string, creating a new string in the form AppendTo+Prefix+InInt+Suffix
@param AppendTo - An existing string to use as the start of the conversion string
@param Prefix - A string to use as a prefix, after the AppendTo string
@param InInt - The int value to convert
@param Suffix - A suffix to append to the end of the conversion string
@return A new string built from the passed parameters
```

<a id="sym-1305900"></a>

## UKismetStringLibrary::BuildString_Bool

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 166 · prototype

```
FString UKismetStringLibrary::BuildString_Bool(const FString & AppendTo,const FString & Prefix,bool InBool,const FString & Suffix)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330555)

Комментарий исходника

```
Converts a boolean->string, creating a new string in the form AppendTo+Prefix+InBool+Suffix
@param AppendTo - An existing string to use as the start of the conversion string
@param Prefix - A string to use as a prefix, after the AppendTo string
@param InBool - The bool value to convert. Will add "true" or "false" to the conversion string
@param Suffix - A suffix to append to the end of the conversion string
@return A new string built from the passed parameters
```

<a id="sym-1305901"></a>

## UKismetStringLibrary::BuildString_Vector

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 177 · prototype

```
FString UKismetStringLibrary::BuildString_Vector(const FString & AppendTo,const FString & Prefix,FVector InVector,const FString & Suffix)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330556)

Комментарий исходника

```
Converts a vector->string, creating a new string in the form AppendTo+Prefix+InVector+Suffix
@param AppendTo - An existing string to use as the start of the conversion string
@param Prefix - A string to use as a prefix, after the AppendTo string
@param InVector - The vector value to convert. Uses the standard FVector::ToString conversion
@param Suffix - A suffix to append to the end of the conversion string
@return A new string built from the passed parameters
```

<a id="sym-1305902"></a>

## UKismetStringLibrary::BuildString_IntVector

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 188 · prototype

```
FString UKismetStringLibrary::BuildString_IntVector(const FString & AppendTo,const FString & Prefix,FIntVector InIntVector2,const FString & Suffix)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330557)

Комментарий исходника

```
Converts an IntVector->string, creating a new string in the form AppendTo+Prefix+InIntVector+Suffix
@param AppendTo - An existing string to use as the start of the conversion string
@param Prefix - A string to use as a prefix, after the AppendTo string
@param InIntVector - The intVector value to convert. Uses the standard FVector::ToString conversion
@param Suffix - A suffix to append to the end of the conversion string
@return A new string built from the passed parameters
```

<a id="sym-1305903"></a>

## UKismetStringLibrary::BuildString_IntVector2

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 199 · prototype

```
FString UKismetStringLibrary::BuildString_IntVector2(const FString & AppendTo,const FString & Prefix,FIntVector2 InIntVector,const FString & Suffix)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330558)

Комментарий исходника

```
Converts an IntVector2->string, creating a new string in the form AppendTo+Prefix+InIntVector+Suffix
@param AppendTo - An existing string to use as the start of the conversion string
@param Prefix - A string to use as a prefix, after the AppendTo string
@param InIntVector - The intVector2 value to convert. Uses the standard FVector::ToString conversion
@param Suffix - A suffix to append to the end of the conversion string
@return A new string built from the passed parameters
```

<a id="sym-1305904"></a>

## UKismetStringLibrary::BuildString_Vector2d

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 210 · prototype

```
FString UKismetStringLibrary::BuildString_Vector2d(const FString & AppendTo,const FString & Prefix,FVector2D InVector2d,const FString & Suffix)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330559)

Комментарий исходника

```
Converts a vector2d->string, creating a new string in the form AppendTo+Prefix+InVector2d+Suffix
@param AppendTo - An existing string to use as the start of the conversion string
@param Prefix - A string to use as a prefix, after the AppendTo string
@param InVector2d - The vector2d value to convert. Uses the standard FVector2D::ToString conversion
@param Suffix - A suffix to append to the end of the conversion string
@return A new string built from the passed parameters
```

<a id="sym-1305905"></a>

## UKismetStringLibrary::BuildString_Rotator

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 221 · prototype

```
FString UKismetStringLibrary::BuildString_Rotator(const FString & AppendTo,const FString & Prefix,FRotator InRot,const FString & Suffix)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330560)

Комментарий исходника

```
Converts a rotator->string, creating a new string in the form AppendTo+Prefix+InRot+Suffix
@param AppendTo - An existing string to use as the start of the conversion string
@param Prefix - A string to use as a prefix, after the AppendTo string
@param InRot	- The rotator value to convert. Uses the standard ToString conversion
@param Suffix - A suffix to append to the end of the conversion string
@return A new string built from the passed parameters
```

<a id="sym-1305906"></a>

## UKismetStringLibrary::BuildString_Object

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 232 · prototype

```
FString UKismetStringLibrary::BuildString_Object(const FString & AppendTo,const FString & Prefix,class UObject * InObj,const FString & Suffix)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330561)

Комментарий исходника

```
Converts a object->string, creating a new string in the form AppendTo+Prefix+object name+Suffix
@param AppendTo - An existing string to use as the start of the conversion string
@param Prefix - A string to use as a prefix, after the AppendTo string
@param InObj - The object to convert. Will insert the name of the object into the conversion string
@param Suffix - A suffix to append to the end of the conversion string
@return A new string built from the passed parameters
```

<a id="sym-1305907"></a>

## UKismetStringLibrary::BuildString_Color

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 243 · prototype

```
FString UKismetStringLibrary::BuildString_Color(const FString & AppendTo,const FString & Prefix,FLinearColor InColor,const FString & Suffix)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330562)

Комментарий исходника

```
Converts a color->string, creating a new string in the form AppendTo+Prefix+InColor+Suffix
@param AppendTo - An existing string to use as the start of the conversion string
@param Prefix - A string to use as a prefix, after the AppendTo string
@param InColor - The linear color value to convert. Uses the standard ToString conversion
@param Suffix - A suffix to append to the end of the conversion string
@return A new string built from the passed parameters
```

<a id="sym-1305908"></a>

## UKismetStringLibrary::BuildString_Name

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 254 · prototype

```
FString UKismetStringLibrary::BuildString_Name(const FString & AppendTo,const FString & Prefix,FName InName,const FString & Suffix)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330563)

Комментарий исходника

```
Converts a color->string, creating a new string in the form AppendTo+Prefix+InName+Suffix
@param AppendTo - An existing string to use as the start of the conversion string
@param Prefix - A string to use as a prefix, after the AppendTo string
@param InName - The name value to convert
@param Suffix - A suffix to append to the end of the conversion string
@return A new string built from the passed parameters
```

<a id="sym-1305909"></a>

## UKismetStringLibrary::Concat_StrStr

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 268 · prototype

```
FString UKismetStringLibrary::Concat_StrStr(const FString & A,const FString & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330516)

Комментарий исходника

```
Concatenates two strings together to make a new string
@param A - The original string
@param B - The string to append to A
@returns A new string which is the concatenation of A+B
```

<a id="sym-1305910"></a>

## UKismetStringLibrary::EqualEqual_StrStr

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 277 · prototype

```
bool UKismetStringLibrary::EqualEqual_StrStr(const FString & A,const FString & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330518)

Комментарий исходника

```
Test if the input strings are equal (A == B)
@param A - The string to compare against
@param B - The string to compare
@returns True if the strings are equal, false otherwise
```

<a id="sym-1305911"></a>

## UKismetStringLibrary::EqualEqual_StriStri

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 286 · prototype

```
bool UKismetStringLibrary::EqualEqual_StriStri(const FString & A,const FString & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330517)

Комментарий исходника

```
Test if the input strings are equal (A == B), ignoring case
@param A - The string to compare against
@param B - The string to compare
@returns True if the strings are equal, false otherwise
```

<a id="sym-1305912"></a>

## UKismetStringLibrary::NotEqual_StrStr

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 295 · prototype

```
bool UKismetStringLibrary::NotEqual_StrStr(const FString & A,const FString & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330520)

Комментарий исходника

```
Test if the input string are not equal (A != B)
@param A - The string to compare against
@param B - The string to compare
@return Returns true if the input strings are not equal, false if they are equal
```

<a id="sym-1305913"></a>

## UKismetStringLibrary::NotEqual_StriStri

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 303 · prototype

```
bool UKismetStringLibrary::NotEqual_StriStri(const FString & A,const FString & B)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330519)

Комментарий исходника

```
Test if the input string are not equal (A != B), ignoring case differences
@param A - The string to compare against
@param B - The string to compare
@return Returns true if the input strings are not equal, false if they are equal
```

<a id="sym-1305914"></a>

## UKismetStringLibrary::Len

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 311 · prototype

```
int32 UKismetStringLibrary::Len(const FString & S)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330521)

Комментарий исходника

```
Returns the number of characters in the string
@param SourceString - The string to measure
@return The number of chars in the string
```

<a id="sym-1305915"></a>

## UKismetStringLibrary::IsEmpty

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 319 · prototype

```
bool UKismetStringLibrary::IsEmpty(const FString & InString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330522)

Комментарий исходника

```
Returns true if the string is empty
@param InString - The string to check
@return Whether or not the string is empty
```

<a id="sym-1305916"></a>

## UKismetStringLibrary::GetSubstring

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 330 · prototype

```
FString UKismetStringLibrary::GetSubstring(const FString & SourceString,int32 StartIndex=0,int32 Length=1)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330564)

Комментарий исходника

```
Returns a substring from the string starting at the specified position
@param SourceString - The string to get the substring from
@param StartIndex - The location in SourceString to use as the start of the substring
@param Length The length of the requested substring

@return The requested substring
```

<a id="sym-1305917"></a>

## UKismetStringLibrary::FindSubstring

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 342 · prototype

```
int32 UKismetStringLibrary::FindSubstring(const FString & SearchIn,const FString & Substring,bool bUseCase=false,bool bSearchFromEnd=false,int32 StartPosition=-1)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330565)

Комментарий исходника

```
Finds the starting index of a substring in the a specified string
@param SearchIn The string to search within
@param Substring The string to look for in the SearchIn string
@param bUseCase Whether or not to be case-sensitive
@param bSearchFromEnd Whether or not to start the search from the end of the string instead of the beginning
@param StartPosition The position to start the search from
@return The index (starting from 0 if bSearchFromEnd is false) of the first occurence of the substring
```

<a id="sym-1305918"></a>

## UKismetStringLibrary::Contains

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 353 · prototype

```
bool UKismetStringLibrary::Contains(const FString & SearchIn,const FString & Substring,bool bUseCase=false,bool bSearchFromEnd=false)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330566)

Комментарий исходника

```
Returns whether this string contains the specified substring.

@param SubStr			Find to search for
@param SearchCase		Indicates whether the search is case sensitive or not ( defaults to ESearchCase::IgnoreCase )
@param SearchDir			Indicates whether the search starts at the begining or at the end ( defaults to ESearchDir::FromStart )
@return					Returns whether the string contains the substring
```

<a id="sym-1305919"></a>

## UKismetStringLibrary::GetCharacterAsNumber

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 362 · prototype

```
int32 UKismetStringLibrary::GetCharacterAsNumber(const FString & SourceString,int32 Index=0)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330567)

Комментарий исходника

```
Gets a single character from the string (as an integer)
@param SourceString - The string to convert
@param Index - Location of the character whose value is required
@return The integer value of the character or 0 if index is out of range
```

<a id="sym-1305920"></a>

## UKismetStringLibrary::ParseIntoArray

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 372 · prototype

```
TArray<FString> UKismetStringLibrary::ParseIntoArray(const FString & SourceString,const FString & Delimiter=FString (" "),const bool CullEmptyStrings=true)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330568)

Комментарий исходника

```
Gets an array of strings from a source string divided up by a separator and empty strings can optionally be culled.
@param SourceString - The string to chop up
@param Delimiter - The string to delimit on
@param CullEmptyStrings = true - Cull (true) empty strings or add them to the array (false)
@return The array of string that have been separated
```

<a id="sym-1305921"></a>

## UKismetStringLibrary::JoinStringArray

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 381 · prototype

```
FString UKismetStringLibrary::JoinStringArray(const TArray<FString> & SourceArray,const FString & Separator=FString (" "))
```

[Разбор связанной реализации](symbols-1331.md#sym-1330569)

Комментарий исходника

```
Concatenates an array of strings into a single string.
@param SourceArray - The array of strings to concatenate.
@param Separator - The string used to separate each element.
@return The final, joined, separated string.
```

<a id="sym-1305922"></a>

## UKismetStringLibrary::GetCharacterArrayFromString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 389 · prototype

```
TArray<FString> UKismetStringLibrary::GetCharacterArrayFromString(const FString & SourceString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330570)

Комментарий исходника

```
Returns an array that contains one entry for each character in SourceString
@param	SourceString	The string to break apart into characters
@return	An array containing one entry for each character in SourceString
```

<a id="sym-1305923"></a>

## UKismetStringLibrary::ToUpper

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 397 · prototype

```
FString UKismetStringLibrary::ToUpper(const FString & SourceString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330571)

Комментарий исходника

```
Returns a string converted to Upper case
@param	SourceString	The string to convert
@return	The string in upper case
```

<a id="sym-1305924"></a>

## UKismetStringLibrary::ToLower

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 405 · prototype

```
FString UKismetStringLibrary::ToLower(const FString & SourceString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330572)

Комментарий исходника

```
Returns a string converted to Lower case
@param	SourceString	The string to convert
@return	The string in lower case
```

<a id="sym-1305925"></a>

## UKismetStringLibrary::LeftPad

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 414 · prototype

```
FString UKismetStringLibrary::LeftPad(const FString & SourceString,int32 ChCount)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330573)

Комментарий исходника

```
Pad the left of this string for a specified number of characters 
@param	SourceString	The string to pad
@param	ChCount			Amount of padding required
@return	The padded string
```

<a id="sym-1305926"></a>

## UKismetStringLibrary::RightPad

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 423 · prototype

```
FString UKismetStringLibrary::RightPad(const FString & SourceString,int32 ChCount)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330574)

Комментарий исходника

```
Pad the right of this string for a specified number of characters
@param	SourceString	The string to pad
@param	ChCount			Amount of padding required
@return	The padded string
```

<a id="sym-1305927"></a>

## UKismetStringLibrary::IsNumeric

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 431 · prototype

```
bool UKismetStringLibrary::IsNumeric(const FString & SourceString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330575)

Комментарий исходника

```
Checks if a string contains only numeric characters
@param	SourceString	The string to check
@return true if the string only contains numeric characters
```

<a id="sym-1305928"></a>

## UKismetStringLibrary::StartsWith

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 440 · prototype

```
bool UKismetStringLibrary::StartsWith(const FString & SourceString,const FString & InPrefix,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330576)

Комментарий исходника

```
Test whether this string starts with given string.

@param SearchCase		Indicates whether the search is case sensitive or not ( defaults to ESearchCase::IgnoreCase )
@return true if this string begins with specified text, false otherwise
```

<a id="sym-1305929"></a>

## UKismetStringLibrary::EndsWith

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 449 · prototype

```
bool UKismetStringLibrary::EndsWith(const FString & SourceString,const FString & InSuffix,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330577)

Комментарий исходника

```
Test whether this string ends with given string.

@param SearchCase		Indicates whether the search is case sensitive or not ( defaults to ESearchCase::IgnoreCase )
@return true if this string ends with specified text, false otherwise
```

<a id="sym-1305930"></a>

## UKismetStringLibrary::MatchesWildcard

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 460 · prototype

```
bool UKismetStringLibrary::MatchesWildcard(const FString & SourceString,const FString & Wildcard,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330578)

Комментарий исходника

```
Searches this string for a given wild card

@param Wildcard		*?-type wildcard
@param SearchCase	Indicates whether the search is case sensitive or not ( defaults to ESearchCase::IgnoreCase )
@return true if this string matches the *?-type wildcard given.
@warning This is a simple, SLOW routine. Use with caution
```

<a id="sym-1305931"></a>

## UKismetStringLibrary::Trim

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 466 · prototype

```
FString UKismetStringLibrary::Trim(const FString & SourceString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330579)

Комментарий исходника

```
Removes whitespace characters from the front of this string.
```

<a id="sym-1305932"></a>

## UKismetStringLibrary::TrimTrailing

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 472 · prototype

```
FString UKismetStringLibrary::TrimTrailing(const FString & SourceString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330580)

Комментарий исходника

```
Removes trailing whitespace characters
```

<a id="sym-1305933"></a>

## UKismetStringLibrary::CullArray

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 482 · prototype

```
int32 UKismetStringLibrary::CullArray(const FString & SourceString,TArray<FString> & InArray)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330581)

Комментарий исходника

```
Takes an array of strings and removes any zero length entries.

@param	InArray	The array to cull

@return	The number of elements left in InArray
```

<a id="sym-1305934"></a>

## UKismetStringLibrary::Reverse

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 488 · prototype

```
FString UKismetStringLibrary::Reverse(const FString & SourceString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330582)

Комментарий исходника

```
Returns a copy of this string, with the characters in reverse order
```

<a id="sym-1305935"></a>

## UKismetStringLibrary::Replace

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 499 · prototype

```
FString UKismetStringLibrary::Replace(const FString & SourceString,const FString & From,const FString & To,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330583)

Комментарий исходника

```
Replace all occurrences of a substring in this string

@param From substring to replace
@param To substring to replace From with
@param SearchCase	Indicates whether the search is case sensitive or not ( defaults to ESearchCase::IgnoreCase )
@return a copy of this string with the replacement made
```

<a id="sym-1305936"></a>

## UKismetStringLibrary::ReplaceInline

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 511 · prototype

```
int32 UKismetStringLibrary::ReplaceInline(FString & SourceString,const FString & SearchText,const FString & ReplacementText,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330584)

Комментарий исходника

```
Replace all occurrences of SearchText with ReplacementText in this string.

@param	SearchText	the text that should be removed from this string
@param	ReplacementText		the text to insert in its place
@param SearchCase	Indicates whether the search is case sensitive or not ( defaults to ESearchCase::IgnoreCase )

@return	the number of occurrences of SearchText that were replaced.
```

<a id="sym-1305937"></a>

## UKismetStringLibrary::Split

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 524 · prototype

```
bool UKismetStringLibrary::Split(const FString & SourceString,const FString & InStr,FString & LeftS,FString & RightS,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase,ESearchDir::Type SearchDir=ESearchDir::FromStart)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330585)

Комментарий исходника

```
Splits this string at given string position case sensitive.

@param InStr The string to search and split at
@param LeftS out the string to the left of InStr, not updated if return is false
@param RightS out the string to the right of InStr, not updated if return is false
@param SearchCase		Indicates whether the search is case sensitive or not ( defaults to ESearchCase::IgnoreCase )
@param SearchDir			Indicates whether the search starts at the begining or at the end ( defaults to ESearchDir::FromStart )
@return true if string is split, otherwise false
```

<a id="sym-1305938"></a>

## UKismetStringLibrary::Left

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 528 · prototype

```
FString UKismetStringLibrary::Left(const FString & SourceString,int32 Count)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330586)

Комментарий исходника

```
Returns the left most given number of characters
```

<a id="sym-1305939"></a>

## UKismetStringLibrary::LeftChop

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 532 · prototype

```
FString UKismetStringLibrary::LeftChop(const FString & SourceString,int32 Count)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330587)

Комментарий исходника

```
Returns the left most characters from the string chopping the given number of characters from the end
```

<a id="sym-1305940"></a>

## UKismetStringLibrary::Right

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 536 · prototype

```
FString UKismetStringLibrary::Right(const FString & SourceString,int32 Count)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330588)

Комментарий исходника

```
Returns the string to the right of the specified location, counting back from the right (end of the word).
```

<a id="sym-1305941"></a>

## UKismetStringLibrary::RightChop

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 540 · prototype

```
FString UKismetStringLibrary::RightChop(const FString & SourceString,int32 Count)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330589)

Комментарий исходника

```
Returns the string to the right of the specified location, counting forward from the left (from the beginning of the word).
```

<a id="sym-1305942"></a>

## UKismetStringLibrary::Mid

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 544 · prototype

```
FString UKismetStringLibrary::Mid(const FString & SourceString,int32 Start,int32 Count)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330590)

Комментарий исходника

```
Returns the substring from Start position for Count characters.
```

<a id="sym-1305943"></a>

## UKismetStringLibrary::DiffString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 568 · prototype

```
FString UKismetStringLibrary::DiffString(const FString & First,const FString & Second)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330597)

Комментарий исходника

```
Returns a string describing the LCS difference between two strings, First and Second.
This function is editor only because it is expensive for large strings. Examples:

("A", "") -> "- [ 0001 |      ] A"
("", "") -> ""
("The quick brown fox", "The quick red fox") -> "~ [ 0001 | 0001 ]
                  The quick brown fox
                            ~~~~~    
                  The quick red   fox"

The numbers between the [], separated by |, are the line numbers in the First and Second string at
which the difference occurs. Preceding the line number information is a symbol identifying the type 
of difference: A tilde (~) indicates a modification, a minus (-) indicates a removal from First, and
a plus (+) indicates an addition to second.

@param First - The string to treat as basis
@param Second - The string to treat as change
@return the LCS difference between the First and Second string
```

<a id="sym-1305944"></a>

## UKismetStringLibrary::TimeSecondsToString

Source/Runtime/Engine/Classes/Kismet/KismetStringLibrary.h, строка 577 · prototype

```
FString UKismetStringLibrary::TimeSecondsToString(float InSeconds)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330604)

Комментарий исходника

```
Convert a number of seconds into minutes:seconds.milliseconds format string (including leading zeroes)

@return A new string built from the seconds parameter
```

<a id="sym-1305945"></a>

## UKismetStringTableLibrary::GetTableId

Source/Runtime/Engine/Classes/Kismet/KismetStringTableLibrary.h, строка 19 · prototype

```
FName UKismetStringTableLibrary::GetTableId(const UStringTable * StringTable)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330605)

<a id="sym-1305946"></a>

## UKismetStringTableLibrary::IsRegisteredTableId

Source/Runtime/Engine/Classes/Kismet/KismetStringTableLibrary.h, строка 23 · prototype

```
bool UKismetStringTableLibrary::IsRegisteredTableId(const FName TableId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330606)

Комментарий исходника

```
Returns true if the given table ID corresponds to a registered string table.
```

<a id="sym-1305947"></a>

## UKismetStringTableLibrary::IsRegisteredTableEntry

Source/Runtime/Engine/Classes/Kismet/KismetStringTableLibrary.h, строка 27 · prototype

```
bool UKismetStringTableLibrary::IsRegisteredTableEntry(const FName TableId,const FString & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330607)

Комментарий исходника

```
Returns true if the given table ID corresponds to a registered string table, and that table has.
```

<a id="sym-1305948"></a>

## UKismetStringTableLibrary::GetTableNamespace

Source/Runtime/Engine/Classes/Kismet/KismetStringTableLibrary.h, строка 31 · prototype

```
FString UKismetStringTableLibrary::GetTableNamespace(const FName TableId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330608)

Комментарий исходника

```
Returns the namespace of the given string table.
```

<a id="sym-1305949"></a>

## UKismetStringTableLibrary::GetTableEntrySourceString

Source/Runtime/Engine/Classes/Kismet/KismetStringTableLibrary.h, строка 35 · prototype

```
FString UKismetStringTableLibrary::GetTableEntrySourceString(const FName TableId,const FString & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330609)

Комментарий исходника

```
Returns the source string of the given string table entry (or an empty string).
```

<a id="sym-1305950"></a>

## UKismetStringTableLibrary::GetTableEntryMetaData

Source/Runtime/Engine/Classes/Kismet/KismetStringTableLibrary.h, строка 39 · prototype

```
FString UKismetStringTableLibrary::GetTableEntryMetaData(const FName TableId,const FString & Key,const FName MetaDataId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330610)

Комментарий исходника

```
Returns the specified meta-data of the given string table entry (or an empty string).
```

<a id="sym-1305951"></a>

## UKismetStringTableLibrary::GetRegisteredStringTables

Source/Runtime/Engine/Classes/Kismet/KismetStringTableLibrary.h, строка 43 · prototype

```
TArray<FName> UKismetStringTableLibrary::GetRegisteredStringTables()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330611)

Комментарий исходника

```
Returns an array of all registered string table IDs
```

<a id="sym-1305952"></a>

## UKismetStringTableLibrary::GetKeysFromStringTable

Source/Runtime/Engine/Classes/Kismet/KismetStringTableLibrary.h, строка 47 · prototype

```
TArray<FString> UKismetStringTableLibrary::GetKeysFromStringTable(const FName TableId)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330613)

Комментарий исходника

```
Returns an array of all keys within the given string table
```

<a id="sym-1305953"></a>

## UKismetStringTableLibrary::GetMetaDataIdsFromStringTableEntry

Source/Runtime/Engine/Classes/Kismet/KismetStringTableLibrary.h, строка 51 · prototype

```
TArray<FName> UKismetStringTableLibrary::GetMetaDataIdsFromStringTableEntry(const FName TableId,const FString & Key)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330615)

Комментарий исходника

```
Returns an array of all meta-data IDs within the given string table entry
```

<a id="sym-1305954"></a>

## UKismetStringTableLibrary::ExportTableToCSVString

Source/Runtime/Engine/Classes/Kismet/KismetStringTableLibrary.h, строка 55 · prototype

```
bool UKismetStringTableLibrary::ExportTableToCSVString(const FName TableId,FString & OutCSVString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330617)

Комментарий исходника

```
Export the key, string, and meta-data information in the given string table to a CSV string (does not export the namespace)
```

<a id="sym-1305955"></a>

## UKismetStringTableLibrary::ExportTableToCSVFile

Source/Runtime/Engine/Classes/Kismet/KismetStringTableLibrary.h, строка 59 · prototype

```
bool UKismetStringTableLibrary::ExportTableToCSVFile(const FName TableId,const FString & Filename)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330618)

Комментарий исходника

```
Export the key, string, and meta-data information in the given string table to a CSV file (does not export the namespace)
```

<a id="sym-1305956"></a>

## UKismetStringTableLibrary::ImportTableFromCSVString

Source/Runtime/Engine/Classes/Kismet/KismetStringTableLibrary.h, строка 63 · prototype

```
bool UKismetStringTableLibrary::ImportTableFromCSVString(const FName TableId,const FString & CSVString)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330619)

Комментарий исходника

```
Import key, string, and meta-data information from a CSV string to the given string table (does not import the namespace)
```

<a id="sym-1305957"></a>

## UKismetStringTableLibrary::ImportTableFromCSVFile

Source/Runtime/Engine/Classes/Kismet/KismetStringTableLibrary.h, строка 67 · prototype

```
bool UKismetStringTableLibrary::ImportTableFromCSVFile(const FName TableId,const FString & Filename)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330620)

Комментарий исходника

```
Import key, string, and meta-data information from a CSV file to the given string table (does not import the namespace)
```

<a id="sym-1305958"></a>

## FGenericStruct::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 95 · prototype

```
FGenericStruct::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1305959"></a>

## UKismetSystemLibrary::StackTrace

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 109 · prototype

```
void UKismetSystemLibrary::StackTrace()
```

Комментарий исходника

```
Prints a stack trace to the log, so you can see how a blueprint got to this node
```

<a id="sym-1305960"></a>

## UKismetSystemLibrary::StackTraceImpl

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 110 · prototype

```
void UKismetSystemLibrary::StackTraceImpl(const FFrame & StackFrame)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330624)

<a id="sym-1305961"></a>

## UKismetSystemLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 111 · function

```
UKismetSystemLibrary::DECLARE_FUNCTION(execStackTrace)
```

AST · строки 111–115

```
113 Операция — P_FINISH
114 Вызывает StackTraceImpl(Stack)
```

<a id="sym-1305962"></a>

## UKismetSystemLibrary::RaiseScriptError

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 124 · prototype

```
void UKismetSystemLibrary::RaiseScriptError(const FString & ErrorMessage=FString ("An error occurred"))
```

[Разбор связанной реализации](symbols-1331.md#sym-1330625)

Комментарий исходника

```
Raises an error in the form of a Blueprint exception.
Logs the error to the Output and Message Log with information pertaining to where the error was raised.

@param ErrorMessage		The error message to display
```

<a id="sym-1305963"></a>

## UKismetSystemLibrary::IsValid

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 128 · prototype

```
bool UKismetSystemLibrary::IsValid(const UObject * Object)
```

[Разбор связанной реализации](symbols-1307.md#sym-1306266)

Комментарий исходника

```
Return true if the object is usable : non-null and not pending kill
```

<a id="sym-1305964"></a>

## UKismetSystemLibrary::IsValidClass

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 132 · prototype

```
bool UKismetSystemLibrary::IsValidClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1307.md#sym-1306267)

Комментарий исходника

```
Return true if the class is usable : non-null and not pending kill
```

<a id="sym-1305965"></a>

## UKismetSystemLibrary::GetObjectName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 136 · prototype

```
FString UKismetSystemLibrary::GetObjectName(const UObject * Object)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330626)

Комментарий исходника

```
Returns the actual object name.
```

<a id="sym-1305966"></a>

## UKismetSystemLibrary::GetPathName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 140 · prototype

```
FString UKismetSystemLibrary::GetPathName(const UObject * Object)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330627)

Комментарий исходника

```
Returns the full path to the specified object as a string
```

<a id="sym-1305967"></a>

## UKismetSystemLibrary::GetSoftObjectPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 144 · prototype

```
FSoftObjectPath UKismetSystemLibrary::GetSoftObjectPath(const UObject * Object)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330628)

Комментарий исходника

```
Returns the full path to the specified object as a Soft Object Path
```

<a id="sym-1305968"></a>

## UKismetSystemLibrary::GetObjectFromSoftPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 149 · prototype

```
UObject * UKismetSystemLibrary::GetObjectFromSoftPath(const FSoftObjectPath & Path)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330629)

Комментарий исходника

```
Gets the UObject associated with a SoftPath, loading if necessary.
```

<a id="sym-1305969"></a>

## UKismetSystemLibrary::GetClassFromSoftPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 153 · prototype

```
UClass * UKismetSystemLibrary::GetClassFromSoftPath(const FSoftClassPath & Path)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330630)

Комментарий исходника

```
Gets the UClass associated with a SoftPath, loading if necessary.
```

<a id="sym-1305970"></a>

## UKismetSystemLibrary::GetSystemPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 159 · prototype

```
FString UKismetSystemLibrary::GetSystemPath(const UObject * Object)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330631)

Комментарий исходника

```
Returns the full file system path to a UObject
If given a non-asset UObject, it will return an empty string
```

<a id="sym-1305971"></a>

## UKismetSystemLibrary::GetDisplayName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 165 · prototype

```
FString UKismetSystemLibrary::GetDisplayName(const UObject * Object)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330632)

Комментарий исходника

```
Returns the display name (or actor label), for displaying as a debugging aid.
Note: In editor builds, this is the actor label.  In non-editor builds, this is the actual object name.  This function should not be used to uniquely identify actors!
It is not localized and should not be used for display to an end user of a game.
```

<a id="sym-1305972"></a>

## UKismetSystemLibrary::GetClassDisplayName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 169 · prototype

```
FString UKismetSystemLibrary::GetClassDisplayName(const UClass * Class)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330633)

Комментарий исходника

```
Returns the display name of a class
```

<a id="sym-1305973"></a>

## UKismetSystemLibrary::GetSoftClassPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 173 · prototype

```
FSoftClassPath UKismetSystemLibrary::GetSoftClassPath(const UClass * Class)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330634)

Комментарий исходника

```
Returns the full path to the specified class as a Soft Class Path (that can be used as a Soft Object Path)
```

<a id="sym-1305974"></a>

## UKismetSystemLibrary::GetClassTopLevelAssetPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 177 · prototype

```
FTopLevelAssetPath UKismetSystemLibrary::GetClassTopLevelAssetPath(const UClass * Class)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330635)

Комментарий исходника

```
Returns the full path to the specified class as a Top Level Asset Path used by asset utilities
```

<a id="sym-1305975"></a>

## UKismetSystemLibrary::GetStructTopLevelAssetPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 181 · prototype

```
FTopLevelAssetPath UKismetSystemLibrary::GetStructTopLevelAssetPath(const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330636)

Комментарий исходника

```
Returns the full path to the specified struct as a Top Level Asset Path used by asset utilities
```

<a id="sym-1305976"></a>

## UKismetSystemLibrary::GetEnumTopLevelAssetPath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 185 · prototype

```
FTopLevelAssetPath UKismetSystemLibrary::GetEnumTopLevelAssetPath(const UEnum * Enum)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330637)

Комментарий исходника

```
Returns the full path to the specified enum as a Top Level Asset Path used by asset utilities
```

<a id="sym-1305977"></a>

## UKismetSystemLibrary::GetOuterObject

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 189 · prototype

```
UObject * UKismetSystemLibrary::GetOuterObject(const UObject * Object)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330638)

Комментарий исходника

```
Returns the outer object of an object.
```

<a id="sym-1305978"></a>

## UKismetSystemLibrary::IsObjectCooked

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 194 · prototype

```
bool UKismetSystemLibrary::IsObjectCooked(const UObject * Object)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330639)

Комментарий исходника

```
Returns true if the object is cooked
```

<a id="sym-1305979"></a>

## UKismetSystemLibrary::ObjectHasEditorOnlyData

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 198 · prototype

```
bool UKismetSystemLibrary::ObjectHasEditorOnlyData(const UObject * Object)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330640)

Комментарий исходника

```
Returns true if the object has its editor-only data
```

<a id="sym-1305980"></a>

## UKismetSystemLibrary::DuplicateObject

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 210 · prototype

```
UObject * UKismetSystemLibrary::DuplicateObject(const UObject * SourceObject,UObject * Outer,const FName Name=NAME_None)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330641)

Комментарий исходника

```
Duplicate an object to a new instance

@param SourceObject	The object being duplicated
@param Outer			The outer to use for the new instance
@param Name			The optional name of the new instance

@return The duplicated object or null if it failed for some reason
```

<a id="sym-1305981"></a>

## UKismetSystemLibrary::GetEngineVersion

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 215 · prototype

```
FString UKismetSystemLibrary::GetEngineVersion()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330642)

Комментарий исходника

```
Engine build number, for displaying to end users.
```

<a id="sym-1305982"></a>

## UKismetSystemLibrary::GetBuildVersion

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 219 · prototype

```
FString UKismetSystemLibrary::GetBuildVersion()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330643)

Комментарий исходника

```
Build version, for displaying to end users in diagnostics.
```

<a id="sym-1305983"></a>

## UKismetSystemLibrary::GetBuildConfiguration

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 223 · prototype

```
FString UKismetSystemLibrary::GetBuildConfiguration()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330644)

Комментарий исходника

```
Build configuration, for displaying to end users in diagnostics.
```

<a id="sym-1305984"></a>

## UKismetSystemLibrary::GetGameName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 227 · prototype

```
FString UKismetSystemLibrary::GetGameName()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330645)

Комментарий исходника

```
Get the name of the current game
```

<a id="sym-1305985"></a>

## UKismetSystemLibrary::GetProjectDirectory

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 231 · prototype

```
FString UKismetSystemLibrary::GetProjectDirectory()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330646)

Комментарий исходника

```
Get the directory of the current project
```

<a id="sym-1305986"></a>

## UKismetSystemLibrary::GetProjectContentDirectory

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 235 · prototype

```
FString UKismetSystemLibrary::GetProjectContentDirectory()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330647)

Комментарий исходника

```
Get the content directory of the current project
```

<a id="sym-1305987"></a>

## UKismetSystemLibrary::GetProjectSavedDirectory

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 239 · prototype

```
FString UKismetSystemLibrary::GetProjectSavedDirectory()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330648)

Комментарий исходника

```
Get the saved directory of the current project
```

<a id="sym-1305988"></a>

## UKismetSystemLibrary::ConvertToRelativePath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 243 · prototype

```
FString UKismetSystemLibrary::ConvertToRelativePath(const FString & Filename)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330649)

Комментарий исходника

```
Converts passed in filename to use a relative path
```

<a id="sym-1305989"></a>

## UKismetSystemLibrary::ConvertToAbsolutePath

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 247 · prototype

```
FString UKismetSystemLibrary::ConvertToAbsolutePath(const FString & Filename)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330650)

Комментарий исходника

```
Converts passed in filename to use a absolute path
```

<a id="sym-1305990"></a>

## UKismetSystemLibrary::NormalizeFilename

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 251 · prototype

```
FString UKismetSystemLibrary::NormalizeFilename(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330651)

Комментарий исходника

```
Convert all / and \ to TEXT("/")
```

<a id="sym-1305991"></a>

## UKismetSystemLibrary::GetGameBundleId

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 259 · prototype

```
FString UKismetSystemLibrary::GetGameBundleId()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330652)

Комментарий исходника

```
Retrieves the game's platform-specific bundle identifier or package name of the game

@return The game's bundle identifier or package name.
```

<a id="sym-1305992"></a>

## UKismetSystemLibrary::GetPlatformUserName

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 263 · prototype

```
FString UKismetSystemLibrary::GetPlatformUserName()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330653)

Комментарий исходника

```
Get the current user name from the OS
```

<a id="sym-1305993"></a>

## UKismetSystemLibrary::GetPlatformUserDir

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 267 · prototype

```
FString UKismetSystemLibrary::GetPlatformUserDir()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330654)

Комментарий исходника

```
Get the current user dir from the OS
```

<a id="sym-1305994"></a>

## UKismetSystemLibrary::DoesImplementInterface

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 271 · prototype

```
bool UKismetSystemLibrary::DoesImplementInterface(const UObject * TestObject,TSubclassOf<UInterface> Interface)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330655)

Комментарий исходника

```
Checks if the given object implements a specific interface, works for both native and blueprint interfacse
```

<a id="sym-1305995"></a>

## UKismetSystemLibrary::DoesClassImplementInterface

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 275 · prototype

```
bool UKismetSystemLibrary::DoesClassImplementInterface(const UClass * TestClass,TSubclassOf<UInterface> Interface)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330656)

Комментарий исходника

```
Checks if the given class implements a specific interface, works for both native and blueprint interfacse
```

<a id="sym-1305996"></a>

## UKismetSystemLibrary::GetGameTimeInSeconds

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 283 · prototype

```
double UKismetSystemLibrary::GetGameTimeInSeconds(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330657)

Комментарий исходника

```
Get the current game time, in seconds. This stops when the game is paused and is affected by slomo. 

@param WorldContextObject	World context
```

<a id="sym-1305997"></a>

## UKismetSystemLibrary::GetFrameCount

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 287 · prototype

```
int64 UKismetSystemLibrary::GetFrameCount()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330658)

Комментарий исходника

```
Returns the value of GFrameCounter, a running count of the number of frames that have occurred.
```

<a id="sym-1305998"></a>

## UKismetSystemLibrary::GetPlatformTime_Seconds

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 297 · prototype

```
double UKismetSystemLibrary::GetPlatformTime_Seconds()
```

[Разбор связанной реализации](symbols-1331.md#sym-1330659)

Комментарий исходника

```
Returns the current platform time in seconds. Not coupled to any gameplay or other containerization logic - this
function is useful for timing execution time or timestamping data. Marked as callable rather than pure because 
implicit evaluation may be confusing, both for blueprint authors and blueprint readers. For implicit execution 
simply wrap it in a blueprint pure function.
```

<a id="sym-1305999"></a>

## UKismetSystemLibrary::IsServer

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 302 · prototype

```
bool UKismetSystemLibrary::IsServer(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330660)

Комментарий исходника

```
Returns whether the world this object is in is the host or not
```

<a id="sym-1306000"></a>

## UKismetSystemLibrary::IsDedicatedServer

Source/Runtime/Engine/Classes/Kismet/KismetSystemLibrary.h, строка 306 · prototype

```
bool UKismetSystemLibrary::IsDedicatedServer(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330661)

Комментарий исходника

```
Returns whether this is running on a dedicated server
```

