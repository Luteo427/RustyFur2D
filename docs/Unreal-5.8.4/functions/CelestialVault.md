# CelestialVault

[Все модули](README.md)

## `` CelestialMaths:ArcsecondsToDegrees ``

Преобразовать угловые секунды в градусы

1 градус = 3600 угловых секунд

`` /Script/CelestialVault.CelestialMaths:ArcsecondsToDegrees ``

## `` CelestialMaths:ArcsecondsToRadians ``

Преобразовать угловые секунды в радианы

2 пи радиан = 360 градусов = 360 * 3600 угловых секунд

`` /Script/CelestialVault.CelestialMaths:ArcsecondsToRadians ``

## `` CelestialMaths:AstronomicalUnitsToMeters ``

Преобразовать астрономические единицы (AU) в метры

1 AU = 149 597 870 700 м

`` /Script/CelestialVault.CelestialMaths:AstronomicalUnitsToMeters ``

## `` CelestialMaths:AstronomicalUnitsToParsec ``

Преобразовать астрономические единицы (а. е.) в парсеки

1 парсек = 206 264,806 а. е.

`` /Script/CelestialVault.CelestialMaths:AstronomicalUnitsToParsec ``

## `` CelestialMaths:BVtoLinearColor ``

Возвращает нормализованные компоненты RGB [0..1] из значения индекса цвета (B-V) *

`` /Script/CelestialVault.CelestialMaths:BVtoLinearColor ``

## `` CelestialMaths:ComputeAberration ``

Рассчитать аберрацию объекта, находящегося на большом расстоянии от Земли.
 В астрономии аберрация — это кажущееся смещение наблюдаемого положения небесного объекта, вызванное конечной скоростью света в сочетании с движением наблюдателя.
 Это не оптическое искажение, это релятивистский эффект, связанный с тем, что свету требуется время, чтобы достичь вас, пока вы движетесь.

`` /Script/CelestialVault.CelestialMaths:ComputeAberration ``

## `` CelestialMaths:Conv_CelestialBodyToString ``

Построитель строк для небесных тел

`` /Script/CelestialVault.CelestialMaths:Conv_CelestialBodyToString ``

## `` CelestialMaths:Conv_DMSToString ``

Построитель строк DMS

`` /Script/CelestialVault.CelestialMaths:Conv_DMSToString ``

## `` CelestialMaths:Conv_DeclinationToString ``

Построитель строк для склонения

`` /Script/CelestialVault.CelestialMaths:Conv_DeclinationToString ``

## `` CelestialMaths:Conv_DegreesToDMSString ``

Построитель строк DMS

`` /Script/CelestialVault.CelestialMaths:Conv_DegreesToDMSString ``

## `` CelestialMaths:Conv_DegreesToHMSString ``

Построитель строк HMS

`` /Script/CelestialVault.CelestialMaths:Conv_DegreesToHMSString ``

## `` CelestialMaths:Conv_HMSToString ``

Построитель строк HMS

`` /Script/CelestialVault.CelestialMaths:Conv_HMSToString ``

## `` CelestialMaths:Conv_PlanetaryBodyToString ``

Построитель строк планет

`` /Script/CelestialVault.CelestialMaths:Conv_PlanetaryBodyToString ``

## `` CelestialMaths:Conv_RightAscensionToString ``

Построитель строк для прямого восхождения

`` /Script/CelestialVault.CelestialMaths:Conv_RightAscensionToString ``

## `` CelestialMaths:Conv_StellarBodyToString ``

Построитель строк звёзд

`` /Script/CelestialVault.CelestialMaths:Conv_StellarBodyToString ``

## `` CelestialMaths:DateTimeToGreenwichMeanSiderealTime ``

Вернуть среднее звёздное время по Гринвичу (GMST) для конкретного DateTime, в градусах

По определению предоставленное DateTime должно быть DateTime в гринвичском меридиане, то есть это DateTime UTC

`` /Script/CelestialVault.CelestialMaths:DateTimeToGreenwichMeanSiderealTime ``

## `` CelestialMaths:DateTimeToGreenwichMeanSiderealTimeUnwrapped ``

Вернуть среднее звёздное время по Гринвичу (GMST) для конкретного DateTime, в градусах, не выполняя каких-либо ModPositive, то есть без помещения в адаптер

По определению предоставленное DateTime должно быть DateTime в гринвичском меридиане, то есть это DateTime UTC

`` /Script/CelestialVault.CelestialMaths:DateTimeToGreenwichMeanSiderealTimeUnwrapped ``

## `` CelestialMaths:DaysToSeconds ``

Конвертирует десятичные значения дней в секунды

`` /Script/CelestialVault.CelestialMaths:DaysToSeconds ``

## `` CelestialMaths:DegreesToArcseconds ``

Преобразовать градусы в угловые секунды

1 градус = 3600 угловых секунд

`` /Script/CelestialVault.CelestialMaths:DegreesToArcseconds ``

## `` CelestialMaths:DegreesToDMS ``

Преобразовать десятичные градусы в градусы, минуты, секунды с соответствующим знаком (true, если значение положительно) *

`` /Script/CelestialVault.CelestialMaths:DegreesToDMS ``

## `` CelestialMaths:DegreesToHMS ``

Преобразовать десятичные градусы с часы, минуты, секунды (один час равен 15 градусам)

`` /Script/CelestialVault.CelestialMaths:DegreesToHMS ``

## `` CelestialMaths:ECEFXYZAUToGeodeticLatLon ``

Преобразует местоположение ECEF для эллипсоида WGS84 в геодезическую широту и долготу.

 Учитывайте, что координаты XYZ:
  - представляют собой координаты ECEF в правосторонней системе координат ECEF (а не левосторонней системе UE в единицах UE)
  - выражены в астрономических единицах (AU)

 Высота возвращается в метрах

`` /Script/CelestialVault.CelestialMaths:ECEFXYZAUToGeodeticLatLon ``

## `` CelestialMaths:EquationOfTheEquinoxes ``

Возврат нутации в прямом восхождении (по-другому, уравнения равноденствий) в градусах

Эта поправка используется при расчёте истинного звёздного времени по Гринвичу на основе гринвичского среднего звёздного времени

`` /Script/CelestialVault.CelestialMaths:EquationOfTheEquinoxes ``

## `` CelestialMaths:GeodeticLatLonToECEFXYZAU ``

Преобразовать геодезические координаты широты и долготы в вектор геоцентрического положения XYZ в координатах ECEF, для эллипсоида WGS84.

 Учитывайте, что координаты XYZ:
  - Представляют собой координаты ECEF в правостороннем кадре ECEF (не левосторонних кадрах UE в единицах UE)
  - Выражены в астрономических единицах (AU)

`` /Script/CelestialVault.CelestialMaths:GeodeticLatLonToECEFXYZAU ``

## `` CelestialMaths:GetBodyCelestialCoordinatesAU ``

Возвращает местоположение планетарного тела относительно Земли, выраженное в небесных координатах (прямое восхождение, склонение, расстояние)
Для более точных вычислений требуется местоположение наблюдателя на Земле
Эта функция также возвращает расстояние между телами, поскольку это может помочь при вычислениях звёздной величины

По умолчанию учитываются релятивистские эффекты (время, необходимое свету для достижения местоположения тела наблюдателя)
Поэтому эта функция возвращает местоположение планетарного тела так, как будто оно было увидено с места нахождения тела наблюдателя в эту юлианскую дату
При bIgnoreRelativisticEffect=true можно проигнорировать это и получить мгновенное местоположение. Это также может сэкономить некоторые вычислительные циклы для близких тел, таких как Луна.
При использовании bGeoCentricObserver=true ожидается, что наблюдатель будет находиться в центре Земли, а широта и долгота игнорируются.

`` /Script/CelestialVault.CelestialMaths:GetBodyCelestialCoordinatesAU ``

## `` CelestialMaths:GetBodyCelestialCoordinatesAU_UsingKnownState ``

Возвращает местоположение планетарного тела относительно Земли, выраженное в небесных координатах (прямое восхождение, склонение, расстояние)
Для более точных вычислений требуется местоположение наблюдателя на Земле
Эта функция также возвращает расстояние между телами, поскольку это может помочь при вычислениях звёздной величины

По умолчанию учитываются релятивистские эффекты (время, необходимое свету для достижения местоположения тела наблюдателя)
Поэтому эта функция возвращает местоположение планетарного тела так, как будто оно было увидено с места нахождения тела наблюдателя в эту юлианскую дату
При bIgnoreRelativisticEffect=true можно проигнорировать это и получить мгновенное местоположение. Это также может сэкономить некоторые вычислительные циклы для близких тел, таких как Луна.
При использовании bGeoCentricObserver=true ожидается, что наблюдатель будет находиться в центре Земли, а широта и долгота игнорируются.

Это переопределение может работать быстрее, если предоставить ему кэш местоположения и скорости Земли, поскольку тогда оно не будет пересчитывать их.

`` /Script/CelestialVault.CelestialMaths:GetBodyCelestialCoordinatesAU_UsingKnownState ``

## `` CelestialMaths:GetEarthCenterTransformECEF ``

Вернуть преобразование, применяемое к модели эллипсоида WGS84, чтобы он располагался в координатах широты, долготы и высоты по касательной к началу координат
Преобразование выражается в кадре ECEF (для местоположения используются единицы измерения метры, правосторонний кадр ECEF)

`` /Script/CelestialVault.CelestialMaths:GetEarthCenterTransformECEF ``

## `` CelestialMaths:GetEarthCenterTransformUEFrame ``

Вернуть преобразование, применяемое к модели эллипсоида WGS84, чтобы он располагался в координатах широты, долготы и высоты по касательной к началу координат
Используется для нахождения вращающегося небесного хранилища для конкретного начала координат в UE
Преобразование подразумевается в системе координат UE (единицы местоположения — единицы UE, левосторонняя система координат UE)

Если Geocentric=true, предполагается, что наблюдатель находится в центре Земли, широта и долгота игнорируются, и эта функция возвращает преобразование, ориентированное по ECEF.

`` /Script/CelestialVault.CelestialMaths:GetEarthCenterTransformUEFrame ``

## `` CelestialMaths:GetEarthRotationAngle ``

Возврат значение угла вращения Земли (в градусах) на основании замера по GMST (среднему звёздному времени по Гринвичу)

Ссылается на угол вращения Земли относительно неподвижных звёзд, в частности, часовой угол средней точки весеннего равноденствия при наблюдении с гринвичского меридиана.
Представляет порядок вращения Земли с момента пересечения средней точкой равноденствия гринвичского меридиана.
Фактически это способ измерения угла поворота Земли относительно точки, служащей астрономическим ориентиром.

`` /Script/CelestialVault.CelestialMaths:GetEarthRotationAngle ``

## `` CelestialMaths:GetIlluminationPercentage ``

вернуть коэффициент освещённости (0..1) тела с учётом его нормализованного возраста и фазы луны

`` /Script/CelestialVault.CelestialMaths:GetIlluminationPercentage ``

## `` CelestialMaths:GetLeapSeconds ``

Возвращает корректировочные секунды для конкретной даты по юлианскому календарю

Корректировочная секунда используется для корректировки Всемирного координированного времени (UTC), чтобы исправить разницу между
точным временем (международным атомным временем (TAI), которое измеряется атомными часами) и имеющим погрешности наблюдаемым истинным солнечным временем (UT1),
которая возникает из-за определённых отклонений и замедления в долгосрочной перспективе вращения Земли.

`` /Script/CelestialVault.CelestialMaths:GetLeapSeconds ``

## `` CelestialMaths:GetMoonNormalizedAgeSimple ``

Возвращает фазу луны на заданную дату

Это приблизительный расчёт на основе ряда лунных циклов с синодическим месяцем, равным 29,53059 дням
Может быть неточен при расчётах за пределами 100 лет до или после 2025 года

`` /Script/CelestialVault.CelestialMaths:GetMoonNormalizedAgeSimple ``

## `` CelestialMaths:GetNutationMatrix ``

Вернуть матрицу нутации
 Матрица нутации учитывает нутацию — небольшое периодическое колебание оси вращения Земли — при преобразовании между "средней" и "истинной" небесными системами координат.

`` /Script/CelestialVault.CelestialMaths:GetNutationMatrix ``

## `` CelestialMaths:GetObserverGeocentricLocationAU ``

Вернуть геоцентрическое положение наблюдателя, расположенного на поверхности Земли, учитывая вращение в эту конкретную JulianDate и используя истинное звёздное время по Гринвичу.

Это положение выражается относительно центра Земли, но в эталонном кадре солнечной системы.
Координаты выражаются в астрономических единицах (AU)

`` /Script/CelestialVault.CelestialMaths:GetObserverGeocentricLocationAU ``

## `` CelestialMaths:GetPlanetaryBodyKinematicState_AU ``

Возвращает местоположение и скорость тела в системах отсчёта VSOP87 и FK5J2000

Это вспомогательная функция для поддержания кэша местоположения тела (например, Земли) и ускорить вычисления, если речь идёт о нескольких других телах.

`` /Script/CelestialVault.CelestialMaths:GetPlanetaryBodyKinematicState_AU ``

## `` CelestialMaths:GetPlanetaryBodyMagnitude ``

Вернуть звёздную величину планетарного тела, наблюдаемого с Земли *

`` /Script/CelestialVault.CelestialMaths:GetPlanetaryBodyMagnitude ``

## `` CelestialMaths:GetPrecessionMatrix ``

Вернуть матрицу прецессии
  Матрица прецессии преобразует координаты из одной опорной экваториальной эпохи в другую, учитывая долговременные вековые изменения оси вращения Земли (прецессия равноденствия).
  Используется для расчёта RA, склонение в промежутке между эпохой J2000 и конкретной датой. (Ось вращения Земли медленно следует за конусом длиной около 26 000 лет, учитывая гравитационный момент от Луны и Солнца.)

`` /Script/CelestialVault.CelestialMaths:GetPrecessionMatrix ``

## `` CelestialMaths:GetPreciseVectorString ``

Возвращает строку, показывающую вектор с большим числом цифр

`` /Script/CelestialVault.CelestialMaths:GetPreciseVectorString ``

## `` CelestialMaths:GetSolarSystemBodyLocationVelocity_VSOP87_AU ``

Возвращает местоположение конкретного тела солнечной системы, в системе координат VSOP

  Кадр VSOP — это «гелиоцентрический эклиптический кадр равноденствия J2000"
    Источник = Солнце (гелиоцентрический)
    Ось координат = среднее значение эклиптической величины и величины равноденствия J2000.0
       Плоскость осей XY: средняя эклиптическая плоскость в эпоху J2000.0
       Ось Х: направлена в сторону средней величины равноденствия в J2000.0
       Ось Z: перпендикулярна плоскости эклиптики

  Возвращённое местоположение выражается в астрономических единицах (AU)
  Релятивистские эффекты игнорируются (см. GetBodyLocation_FK5J2000_AU_Relativistic)

`` /Script/CelestialVault.CelestialMaths:GetSolarSystemBodyLocationVelocity_VSOP87_AU ``

## `` CelestialMaths:GetSolarSystemBodyLocation_VSOP87_Relativistic ``

Возвращает местоположение конкретного тела солнечной системы, в системе координат VSOP

  Система координат VSOP — это гелиоцентрическая эклиптическая система координат равноденствия J2000
    Начало координат — Солнце (гелиоцентрический)
    Ось координат = среднее значение эклиптики и равноденствия J2000.0
       Плоскость осей XY: средняя эклиптическая плоскость в эпоху J2000.0
       Ось Х: направлена в сторону средней величины равноденствия в J2000.0
       Ось Z: перпендикулярна плоскости эклиптики

  Возвращённое местоположение выражается в астрономических единицах (а. е.)

Возвращённое местоположение и местоположение тела наблюдателя выражаются в астрономических единицах (а. е.)
Учитываются релятивистские эффекты (время, затрачиваемое на достижение светом местоположения тела наблюдателя)
Поэтому эта функция возвращает местоположение планетарного тела так, как будто оно было увидено с места нахождения тела наблюдателя в эту юлианскую дату

`` /Script/CelestialVault.CelestialMaths:GetSolarSystemBodyLocation_VSOP87_Relativistic ``

## `` CelestialMaths:GetSpeedOfLight ``

Возвращает скорость света 299 792 458 (м/сек) *

`` /Script/CelestialVault.CelestialMaths:GetSpeedOfLight ``

## `` CelestialMaths:GetSunInformation ``

Рассчитать все свойства Солнца для конкретной даты по юлианскому календарю

`` /Script/CelestialVault.CelestialMaths:GetSunInformation ``

## `` CelestialMaths:GetSunInformation_UsingKnownState ``

Вычислить все свойства Солнца для определённой юлианской даты

Это переопределение может работать быстрее, если предоставить ему кэш местоположения и скорости Земли, поскольку тогда оно не будет пересчитывать их.
Если bGeocentric имеет значение true, широта и долгота игнорируются.

`` /Script/CelestialVault.CelestialMaths:GetSunInformation_UsingKnownState ``

## `` CelestialMaths:InternationalAtomicTimeToTerrestrialTime ``

Возвращает земное время в секундах СИ

TT = TAI + 32,184 сек.;

`` /Script/CelestialVault.CelestialMaths:InternationalAtomicTimeToTerrestrialTime ``

## `` CelestialMaths:JulianDateToGreenwichApparentSiderealTime ``

Вернуть истинное звёздное время по Гринвичу (GAST) для конкретных даты и времени по всемирному координированному времени, в градусах.

Истинное звёздно время по Гринвичу определяется посредством коррекции среднего звёздного времени по Гринвичу.
Коррекция выполняется на основе нутации (уравнения равноденствий), определяющей отклонения точки равноденствия.

`` /Script/CelestialVault.CelestialMaths:JulianDateToGreenwichApparentSiderealTime ``

## `` CelestialMaths:JulianDateToGreenwichMeanSiderealTime ``

Вернуть среднее звёздное время по Гринвичу (GMST) для конкретной даты юлианского календаря, в градусах.

`` /Script/CelestialVault.CelestialMaths:JulianDateToGreenwichMeanSiderealTime ``

## `` CelestialMaths:JulianDateToInternationalAtomicTime ``

Возвращает международное атомное время в секундах СИ

TAI = GetLeapSeconds(JulianDate) + DaysToSeconds(JulianDate);

`` /Script/CelestialVault.CelestialMaths:JulianDateToInternationalAtomicTime ``

## `` CelestialMaths:JulianDateToJulianCenturies ``

Возвращает юлианский век

Юлианский век = (дата по юлианскому календарю - 2451545,0) / 36525,0

`` /Script/CelestialVault.CelestialMaths:JulianDateToJulianCenturies ``

## `` CelestialMaths:JulianDateToUTCDateTime ``

Вернуть всемирное координированное время для конкретной даты юлианского календаря *

`` /Script/CelestialVault.CelestialMaths:JulianDateToUTCDateTime ``

## `` CelestialMaths:JulianDateToVSOP87Time ``

Преобразует дату по юлианскому календарю в соответствующее значение VSOP87Time, пригодное для расчётов VSOP87

В уравнениях VSOP87 значение времени не относится к столетиям юлианского календаря!
> При условии выражения даты по юлианскому календарю JD в динамическом времени T = (TAI+32.184s), уравнения VSOP дают время = (T-2451545)/365250
    > Знаменатель равен 365250, а не 36525.
    > Это связано с тем, что VSOP87 выражает время в единицах, равных 10 000 лет по юлианскому календарю (1 тысячелетие по юлианскому календарю = 100 столетий = 36 525 × 100 дней).

`` /Script/CelestialVault.CelestialMaths:JulianDateToVSOP87Time ``

## `` CelestialMaths:LocalSideralTime ``

Возвращает звёздное время для определённой долготы и GMST *

`` /Script/CelestialVault.CelestialMaths:LocalSideralTime ``

## `` CelestialMaths:LocalTimeToUTCTime ``

Возвращает универсальное скоординированное время для определённого местного времени, используя информацию о часовом поясе и переходе на летнее время *

`` /Script/CelestialVault.CelestialMaths:LocalTimeToUTCTime ``

## `` CelestialMaths:MetersToAstronomicalUnits ``

Преобразовать метры в астрономические единицы (AU)

1 AU = 149 597 870 700 м

`` /Script/CelestialVault.CelestialMaths:MetersToAstronomicalUnits ``

## `` CelestialMaths:ModPositive ``

Специальная функция модификации, всегда возвращающая положительные значения

`` /Script/CelestialVault.CelestialMaths:ModPositive ``

## `` CelestialMaths:Nutation2000BTruncated ``

Приближённое значение модели нутации IAU2000A/B, используемое в уравнении равноденствий и обладающее достаточной точностью для расчётов VSOP87

`` /Script/CelestialVault.CelestialMaths:Nutation2000BTruncated ``

## `` CelestialMaths:ParsecsToAstronomicalUnits ``

Преобразовать парсеки в астрономические единицы (AU)

1 парсек = 206 264.806 AU

`` /Script/CelestialVault.CelestialMaths:ParsecsToAstronomicalUnits ``

## `` CelestialMaths:RADECToXYZ_RH ``

Преобразовать полярные координаты в декартовы координаты с использованием правостороннего кадра

`` /Script/CelestialVault.CelestialMaths:RADECToXYZ_RH ``

## `` CelestialMaths:SecondsToDay ``

Преобразует секунды в десятичные дни

`` /Script/CelestialVault.CelestialMaths:SecondsToDay ``

## `` CelestialMaths:UTCDateTimeToJulianDate ``

Вернуть дату юлианского календаря для конкретного всемирного координированного времени *

`` /Script/CelestialVault.CelestialMaths:UTCDateTimeToJulianDate ``

## `` CelestialMaths:UTCTimeToLocalTime ``

Вернуть локальное время для определённого универсального скоординированного времени при помощи информации о часовом поясе и переходе на летнее время *

`` /Script/CelestialVault.CelestialMaths:UTCTimeToLocalTime ``

## `` CelestialMaths:WGS84GeocentricRadius ``

Вернуть радиус WGS84 (в метрах) для определённой широты

`` /Script/CelestialVault.CelestialMaths:WGS84GeocentricRadius ``

## `` CelestialMaths:XYZToRADEC_RH ``

Преобразовать декартовы координаты в полярные координаты с использованием правого кадра

`` /Script/CelestialVault.CelestialMaths:XYZToRADEC_RH ``

## `` CelestialVaultDaySequenceActor:ComputeCurrentMoonInfo ``

Возвращает информацию о небесном теле для Луны на текущие дату и время

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:ComputeCurrentMoonInfo ``

## `` CelestialVaultDaySequenceActor:ComputeCurrentSunInfo ``

Возвращает информацию о небесном теле для Солнца на текущие дату и время

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:ComputeCurrentSunInfo ``

## `` CelestialVaultDaySequenceActor:ComputeMoonInfo ``

Возвращает информацию о небесном теле для луны, в конкретную дату по юлианскому календарю

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:ComputeMoonInfo ``

## `` CelestialVaultDaySequenceActor:ComputeMoonInfo_UsingKnownState ``

Возвращает информацию о небесном теле для луны, в конкретную дату по юлианскому календарю

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:ComputeMoonInfo_UsingKnownState ``

## `` CelestialVaultDaySequenceActor:ComputeSunInfo ``

Возвращает информацию о небесном теле для солнца, в конкретную дату по юлианскому календарю

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:ComputeSunInfo ``

## `` CelestialVaultDaySequenceActor:ComputeSunInfo_UsingKnownState ``

Возвращает информацию о небесном теле для солнца, в конкретную дату по юлианскому календарю

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:ComputeSunInfo_UsingKnownState ``

## `` CelestialVaultDaySequenceActor:GetCelestialVaultAngle ``

Возвращает угол свода для определенного времени — это угол GMST…

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:GetCelestialVaultAngle ``

## `` CelestialVaultDaySequenceActor:GetClosestPlanetaryBody ``

Возврат информации о планетарном теле (луне, планете), которое ближе всего расположено к конкретному направлению, в пределах угловых допусков

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:GetClosestPlanetaryBody ``

## `` CelestialVaultDaySequenceActor:GetClosestStar ``

Возврат информации о небесном теле для звезды, которая ближе всего расположена к конкретному направлению, в пределах угловых допусков

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:GetClosestStar ``

## `` CelestialVaultDaySequenceActor:GetDate ``

Возвращает текущий определённый день, без какого-либо времени, поскольку время будет контролироваться временем суток DaySequence; использует момент времени "Сейчас" или свойства "год/месяц/день"

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:GetDate ``

## `` CelestialVaultDaySequenceActor:GetDateAndTime ``

Возвращает текущий определённый день, с временем, определённым временем суток DaySequence

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:GetDateAndTime ``

## `` CelestialVaultDaySequenceActor:GetJulianDate ``

Возвращает текущий определённый день со временем, заданным параметром DaySequence Time of Day

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:GetJulianDate ``

## `` CelestialVaultDaySequenceActor:GetPlanetaryBodyByVSOP87Type ``

Вернуть информацию о небесном теле для конкретного планетарного тела (по типу его орбиты)

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:GetPlanetaryBodyByVSOP87Type ``

## `` CelestialVaultDaySequenceActor:IsDaylightSavingsAtTimeOfDay ``

Возвращает true, если текущая дата актора небесного хранилища с произвольным временем суток находится в пределах периода летнего времени

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:IsDaylightSavingsAtTimeOfDay ``

## `` CelestialVaultDaySequenceActor:IsDaylightSavingsNow ``

Возвращает значение true, если текущая дата и время актора небесного хранилища находятся в пределах периода летнего времени

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:IsDaylightSavingsNow ``

## `` CelestialVaultDaySequenceActor:SetMoonDiscAge ``

Установить возраст (фазу) Луны вручную

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:SetMoonDiscAge ``

## `` CelestialVaultDaySequenceActor:Stop ``

Сбросить последовательность в исходное состояние: начальный день + начальное время суток

`` /Script/CelestialVault.CelestialVaultDaySequenceActor:Stop ``

## `` DaylightSavings:GetWeekDay ``

Вернуть день из конкретной даты

`` /Script/CelestialVault.DaylightSavings:GetWeekDay ``

## `` DaylightSavings:IsDaylightSavings ``

Проверить, определена ли конкретная дата в пределах диапазона дат летнего времени его правилами.

`` /Script/CelestialVault.DaylightSavings:IsDaylightSavings ``

## `` DaylightSavings:LastWeekdayInMonth ``

Сообщить дату последнего выходного конкретного месяца указанного года и месяца (1..31)

`` /Script/CelestialVault.DaylightSavings:LastWeekdayInMonth ``

## `` DaylightSavings:NthWeekdayInMonth ``

Сообщить n-й выходной месяца в конкретном году и месяце — возвращает (1..31) либо 0, если n-й выходной не существует

`` /Script/CelestialVault.DaylightSavings:NthWeekdayInMonth ``

## `` DaylightSavings:ToDate ``

Вернуть дату, заданную конкретным правилом летнего времени

`` /Script/CelestialVault.DaylightSavings:ToDate ``

## `` DaylightSavings:ToString ``

Вернуть строку с датой, которая задана конкретным правилом летнего времени

`` /Script/CelestialVault.DaylightSavings:ToString ``

## `` VSOP87:GetEMBLocation ``

Вернуть местоположение центра массы Луны в динамическом эклиптическом кадре VSOP87 J2000 — Входное время относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetEMBLocation ``

## `` VSOP87:GetEMBVelocity ``

Вернуть скорость центра масс Земли и Луны в динамической эклиптической системе координат VSOP87 J2000 — время входа относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetEMBVelocity ``

## `` VSOP87:GetEarthLocation ``

Вернуть местоположение Земли в динамической эклиптической системе координат VSOP87 J2000 — время входа относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetEarthLocation ``

## `` VSOP87:GetEarthVelocity ``

Вернуть скорость Земли в динамическом эклиптическом кадре VSOP87 J2000 — Входное время относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetEarthVelocity ``

## `` VSOP87:GetJupiterLocation ``

Вернуть местоположение Юпитера в динамическом эклиптическом кадре VSOP87 J2000 — Входное время относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetJupiterLocation ``

## `` VSOP87:GetJupiterVelocity ``

Вернуть скорость Юпитера в динамическом эклиптическом кадре VSOP87 J2000 — Входное время относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetJupiterVelocity ``

## `` VSOP87:GetMarsLocation ``

Вернуть местоположение Марса в динамическом эклиптическом кадре VSOP87 J2000 — Входное время относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetMarsLocation ``

## `` VSOP87:GetMarsVelocity ``

Вернуть скорость Марса в динамической эклиптической системе координат VSOP87 J2000 — время входа относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetMarsVelocity ``

## `` VSOP87:GetMercuryLocation ``

Вернуть местоположение Меркурия в динамической эклиптической системе координат VSOP87 J2000 — время входа относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetMercuryLocation ``

## `` VSOP87:GetMercuryVelocity ``

Вернуть скорость Меркурия в динамической эклиптической системе координат VSOP87 J2000 — время входа относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetMercuryVelocity ``

## `` VSOP87:GetMoonLocation ``

Вернуть местоположение Луны в динамической эклиптической системе координат VSOP87 J2000 — время входа относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetMoonLocation ``

## `` VSOP87:GetMoonVelocity ``

Вернуть скорость Луны в динамической эклиптической системе координат VSOP87 J2000 — время входа относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetMoonVelocity ``

## `` VSOP87:GetNeptuneLocation ``

Вернуть местоположение Нептуна в динамической эклиптической системе координат VSOP87 J2000 — время входа относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetNeptuneLocation ``

## `` VSOP87:GetNeptuneVelocity ``

Вернуть скорость Нептуна в динамическом эклиптическом кадре VSOP87 J2000 — Входное время относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetNeptuneVelocity ``

## `` VSOP87:GetSaturnLocation ``

Вернуть скорость Нептуна в динамической эклиптической системе координат VSOP87 J2000 — время входа относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetSaturnLocation ``

## `` VSOP87:GetSaturnVelocity ``

Вернуть скорость Сатурна в динамической эклиптической системе координат VSOP87 J2000 — время входа относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetSaturnVelocity ``

## `` VSOP87:GetUranusLocation ``

Вернуть местоположение Урана в динамической эклиптической системе координат VSOP87 J2000 — время входа относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetUranusLocation ``

## `` VSOP87:GetUranusVelocity ``

Вернуть скорость Урана в динамической эклиптической системе координат VSOP87 J2000 — время входа относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetUranusVelocity ``

## `` VSOP87:GetVenusLocation ``

Вернуть местоположение Венеры в динамической эклиптической системе координат VSOP87 J2000 — время входа относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetVenusLocation ``

## `` VSOP87:GetVenusVelocity ``

Вернуть скорость Венеры в динамическом эклиптическом кадре VSOP87 J2000 — Входное время относится к модели VSOP87, а не к дням по юлианскому календарю

`` /Script/CelestialVault.VSOP87:GetVenusVelocity ``

