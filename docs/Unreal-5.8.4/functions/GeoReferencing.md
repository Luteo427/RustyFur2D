# GeoReferencing

[Все модули](README.md)

## `` GeoReferencingBFL:ToCompactText ``

Преобразует значение LargeCoordinates в форматированный текст, имеющий вид \'(X, Y, Z)\'

`` /Script/GeoReferencing.GeoReferencingBFL:ToCompactText ``

## `` GeoReferencingBFL:ToFullText ``

Конвертирует значение LargeCoordinates в локализованный форматированный текст, имеющий вид \'X= Y= Z=\'

`` /Script/GeoReferencing.GeoReferencingBFL:ToFullText ``

## `` GeoReferencingBFL:ToSeparateTexts ``

Преобразует значение LargeCoordinates в 3 отдельных текстовых значения

`` /Script/GeoReferencing.GeoReferencingBFL:ToSeparateTexts ``

## `` GeoReferencingSystem:ApplySettings ``

Если потребуется изменить свойства определения начала координат или CRS во время выполнения приложения; эту функцию необходимо вызвать для обновления внутреннего кэша преобразований.
Обратите внимание, что это не рекомендуемая практика, поскольку она не приведёт к соответствующему перемещению акторов уровня.
Однако это может пригодиться, если вы будете самостоятельно перемещать акторы, а также если необходимо изменить одно значение CRS, используемое для отображения координат.

`` /Script/GeoReferencing.GeoReferencingSystem:ApplySettings ``

## `` GeoReferencingSystem:EngineToGeographic ``

Преобразовать вектор, выраженный в пространстве ENGINE, в GEOGRAPHIC CRS

`` /Script/GeoReferencing.GeoReferencingSystem:EngineToGeographic ``

## `` GeoReferencingSystem:GeographicToEngine ``

Преобразовать вектор, выраженный в GEOGRAPHIC CRS, в пространство ENGINE

`` /Script/GeoReferencing.GeoReferencingSystem:GeographicToEngine ``

## `` GeoReferencingSystem:GetENUVectorsAtEngineLocation ``

Получить векторы, направленные на северо-восток и вверх, в определённом расположении

`` /Script/GeoReferencing.GeoReferencingSystem:GetENUVectorsAtEngineLocation ``

## `` GeoReferencingSystem:GetENUVectorsAtGeographicLocation ``

Получить векторы, направленные на северо-восток и вверх, в определённом расположении

`` /Script/GeoReferencing.GeoReferencingSystem:GetENUVectorsAtGeographicLocation ``

## `` GeoReferencingSystem:GetGeographicEllipsoidMaxRadius ``

Найти базовый географический эллипсоид CRS и вернуть его максимальный радиус

`` /Script/GeoReferencing.GeoReferencingSystem:GetGeographicEllipsoidMaxRadius ``

## `` GeoReferencingSystem:GetGeographicEllipsoidMinRadius ``

Найти базовый географический эллипсоид CRS и вернуть его минимальный радиус

`` /Script/GeoReferencing.GeoReferencingSystem:GetGeographicEllipsoidMinRadius ``

## `` GeoReferencingSystem:GetPlanetCenterTransform ``

Установить это преобразование эллипсоида таким образом, чтобы объект располагался по касательной к началу координат.

`` /Script/GeoReferencing.GeoReferencingSystem:GetPlanetCenterTransform ``

## `` GeoReferencingSystem:GetProjectedEllipsoidMaxRadius ``

Найти базовый проецируемый эллипсоид CRS и вернуть его максимальный радиус

`` /Script/GeoReferencing.GeoReferencingSystem:GetProjectedEllipsoidMaxRadius ``

## `` GeoReferencingSystem:GetProjectedEllipsoidMinRadius ``

Найти базовый проецируемый эллипсоид CRS и вернуть его минимальный радиус

`` /Script/GeoReferencing.GeoReferencingSystem:GetProjectedEllipsoidMinRadius ``

## `` GeoReferencingSystem:GetTangentTransformAtEngineLocation ``

Получить преобразование для обнаружения касательной объекта к эллипсоиду в заданном местоположении

`` /Script/GeoReferencing.GeoReferencingSystem:GetTangentTransformAtEngineLocation ``

## `` GeoReferencingSystem:GetTangentTransformAtGeographicLocation ``

Получить преобразование для обнаружения касательной объекта к эллипсоиду в заданном местоположении

`` /Script/GeoReferencing.GeoReferencingSystem:GetTangentTransformAtGeographicLocation ``

## `` GeoReferencingSystem:IsCRSStringValid ``

Проверяет, соответствует ли строка допустимому дескриптору CRS

`` /Script/GeoReferencing.GeoReferencingSystem:IsCRSStringValid ``

## `` GeoReferencingSystem:K2_ECEFToEngine ``

Преобразовать вектор, выраженный в ECEF CRS, в пространство ENGINE

`` /Script/GeoReferencing.GeoReferencingSystem:K2_ECEFToEngine ``

## `` GeoReferencingSystem:K2_ECEFToGeographic ``

Преобразовать координаты в формате ECEF CRS в GEOGRAPHIC CRS

`` /Script/GeoReferencing.GeoReferencingSystem:K2_ECEFToGeographic ``

## `` GeoReferencingSystem:K2_ECEFToProjected ``

Преобразовать координату, выраженную в ECEF CRS, в PROJECTED CRS

`` /Script/GeoReferencing.GeoReferencingSystem:K2_ECEFToProjected ``

## `` GeoReferencingSystem:K2_EngineToECEF ``

Преобразовать вектор, выраженный в пространстве ENGINE, в ECEF CRS

`` /Script/GeoReferencing.GeoReferencingSystem:K2_EngineToECEF ``

## `` GeoReferencingSystem:K2_EngineToProjected ``

Преобразовать вектор, выраженный в пространстве ENGINE, в PROJECTED CRS

`` /Script/GeoReferencing.GeoReferencingSystem:K2_EngineToProjected ``

## `` GeoReferencingSystem:K2_GeographicToECEF ``

Преобразовать координаты в формате GEOGRAPHIC CRS в ECEF CRS

`` /Script/GeoReferencing.GeoReferencingSystem:K2_GeographicToECEF ``

## `` GeoReferencingSystem:K2_GeographicToProjected ``

Преобразовать координаты в формате GEOGRAPHIC CRS в PROJECTED CRS

`` /Script/GeoReferencing.GeoReferencingSystem:K2_GeographicToProjected ``

## `` GeoReferencingSystem:K2_GetECEFENUVectorsAtECEFLocation ``

Получить векторы, направленные на северо-восток и вверх, в определённом расположении (в кадре ECEF, а не в кадре движка!)

`` /Script/GeoReferencing.GeoReferencingSystem:K2_GetECEFENUVectorsAtECEFLocation ``

## `` GeoReferencingSystem:K2_GetENUVectorsAtECEFLocation ``

Получить векторы, направленные на северо-восток и вверх, в определённом расположении

`` /Script/GeoReferencing.GeoReferencingSystem:K2_GetENUVectorsAtECEFLocation ``

## `` GeoReferencingSystem:K2_GetENUVectorsAtProjectedLocation ``

Получить векторы, направленные на северо-восток и вверх, в определённом расположении

`` /Script/GeoReferencing.GeoReferencingSystem:K2_GetENUVectorsAtProjectedLocation ``

## `` GeoReferencingSystem:K2_GetTangentTransformAtECEFLocation ``

Получить преобразование для обнаружения касательной объекта к эллипсоиду в заданном местоположении

`` /Script/GeoReferencing.GeoReferencingSystem:K2_GetTangentTransformAtECEFLocation ``

## `` GeoReferencingSystem:K2_GetTangentTransformAtProjectedLocation ``

Получить преобразование для обнаружения касательной объекта к эллипсоиду в заданном местоположении

`` /Script/GeoReferencing.GeoReferencingSystem:K2_GetTangentTransformAtProjectedLocation ``

## `` GeoReferencingSystem:K2_ProjectedToECEF ``

Преобразовать координату, выраженную в PROJECTED CRS, в ECEF CRS

`` /Script/GeoReferencing.GeoReferencingSystem:K2_ProjectedToECEF ``

## `` GeoReferencingSystem:K2_ProjectedToEngine ``

Преобразовать вектор, выраженный в PROJECTED CRS, в пространство ENGINE

`` /Script/GeoReferencing.GeoReferencingSystem:K2_ProjectedToEngine ``

## `` GeoReferencingSystem:K2_ProjectedToGeographic ``

Преобразовать координату, выраженную в PROJECTED CRS, в GEOGRAPHIC CRS

`` /Script/GeoReferencing.GeoReferencingSystem:K2_ProjectedToGeographic ``

## `` GeographicCoordinatesFunctionLibrary:MakeGeographicCoordinates ``

Создать географические координаты из FVector, где X — широта, Y — долгота, Z — высота

`` /Script/GeoReferencing.GeographicCoordinatesFunctionLibrary:MakeGeographicCoordinates ``

## `` GeographicCoordinatesFunctionLibrary:ToCompactText ``

Преобразует значение GeographicCoordinates в форматированный текст, имеющий вид "(X, Y, Z)"

`` /Script/GeoReferencing.GeographicCoordinatesFunctionLibrary:ToCompactText ``

## `` GeographicCoordinatesFunctionLibrary:ToFullText ``

Преобразует значение GeographicCoordinates в локализованный форматированный текст, имеющий вид "X= Y= Z="

`` /Script/GeoReferencing.GeographicCoordinatesFunctionLibrary:ToFullText ``

## `` GeographicCoordinatesFunctionLibrary:ToLatLongAltVector ``

Представить географические координаты как FVector, где X=широта, Y=долгота, Z=высота

`` /Script/GeoReferencing.GeographicCoordinatesFunctionLibrary:ToLatLongAltVector ``

## `` GeographicCoordinatesFunctionLibrary:ToSeparateTexts ``

Преобразует значение GeographicCoordinates в 3 отдельных текстовых значения

`` /Script/GeoReferencing.GeographicCoordinatesFunctionLibrary:ToSeparateTexts ``

## `` RoundPlanetPawn:DecreaseSpeedScalar ``

Снижение скаляра скорости — эквивалент MouseWheel Down

`` /Script/GeoReferencing.RoundPlanetPawn:DecreaseSpeedScalar ``

## `` RoundPlanetPawn:FlyToLocationECEF ``

Начать плавный полёт камеры к заданному пункту назначения ECEF, чтобы камера осталась на установленных значениях поворота и наклона.
Полёт можно запустить или отменить при перемещении пешки пользователем

`` /Script/GeoReferencing.RoundPlanetPawn:FlyToLocationECEF ``

## `` RoundPlanetPawn:FlyToLocationGeographic ``

Начать плавный полёт камеры к пункту назначения заданной широты/долготы, чтобы камера осталась на установленных значениях поворота и наклона.
Полёт можно запустить или отменить при перемещении пешки пользователем

`` /Script/GeoReferencing.RoundPlanetPawn:FlyToLocationGeographic ``

## `` RoundPlanetPawn:FlyToLocationLatitudeLongitudeAltitude ``

Начать плавный полёт камеры к пункту назначения заданной широты/долготы, чтобы камера осталась на установленных значениях поворота и наклона.
Полёт можно запустить или отменить при перемещении пешки пользователем

`` /Script/GeoReferencing.RoundPlanetPawn:FlyToLocationLatitudeLongitudeAltitude ``

## `` RoundPlanetPawn:IncreaseSpeedScalar ``

Увеличение скаляра скорости — эквивалент MouseWheel Up

`` /Script/GeoReferencing.RoundPlanetPawn:IncreaseSpeedScalar ``

## `` RoundPlanetPawn:InterruptFlyToLocation ``

Остановить текущее движение "Полёт к местоположению"

`` /Script/GeoReferencing.RoundPlanetPawn:InterruptFlyToLocation ``

## `` RoundPlanetPawn:ResetSpeedScalar ``

Сбросить скаляр скорости на значение по умолчанию (равносильно нажатию средней кнопки мыши)

`` /Script/GeoReferencing.RoundPlanetPawn:ResetSpeedScalar ``

