# DMXFixtures

[Все модули](README.md)

## `` DMXFixtureActor:InitializeFixture ``

ФУНКЦИИ---------------------------------

`` /Script/DMXFixtures.DMXFixtureActor:InitializeFixture ``

## `` DMXFixtureActor:SetLightCastShadow ``

Устанавливает, создаёт ли источник света тени

`` /Script/DMXFixtures.DMXFixtureActor:SetLightCastShadow ``

## `` DMXFixtureActor:SetLightColorTemp ``

Устанавливает новую цветовую температуру света

`` /Script/DMXFixtures.DMXFixtureActor:SetLightColorTemp ``

## `` DMXFixtureActor:SetLightDistanceMax ``

Устанавливает новое максимальное расстояние освещения

`` /Script/DMXFixtures.DMXFixtureActor:SetLightDistanceMax ``

## `` DMXFixtureActor:SetLightIntensityMax ``

Устанавливает новую максимальную интенсивность освещения

`` /Script/DMXFixtures.DMXFixtureActor:SetLightIntensityMax ``

## `` DMXFixtureActor:SetPointlightIntensityScale ``

Устанавливает новую шкалу интенсивности света точечного светильника

`` /Script/DMXFixtures.DMXFixtureActor:SetPointlightIntensityScale ``

## `` DMXFixtureActor:SetSpotlightIntensityScale ``

Устанавливает новую шкалу интенсивности света прожектора

`` /Script/DMXFixtures.DMXFixtureActor:SetSpotlightIntensityScale ``

## `` DMXFixtureActor:UpdateSpotLightIntensity ``

Обновляет интенсивность света прожектора.
При расчёте интенсивности учитываются максимальная интенсивность света, масштаб интенсивности света прожектора и угол конуса.
Эту функцию следует использовать вместо непосредственной установки интенсивности света прожектора.

`` /Script/DMXFixtures.DMXFixtureActor:UpdateSpotLightIntensity ``

## `` DMXFixtureActorBase:PushNormalizedValuesPerAttribute ``

Передаёт значения DMX на светильник. Ожидает нормализованные значения в диапазоне от 0.0f до 1.0f

`` /Script/DMXFixtures.DMXFixtureActorBase:PushNormalizedValuesPerAttribute ``

## `` DMXFixtureComponent:GetParentFixtureActor ``

Если имеется привязка к актору светильника DMX, возвращает актор родительского светильника.

`` /Script/DMXFixtures.DMXFixtureComponent:GetParentFixtureActor ``

## `` DMXFixtureComponent:GetSupportedDMXAttributes ``

Эта функция должна быть реализована для того, чтобы другие объекты (например,Datasmith) знали, какие атрибуты может обрабатывать данный компонент

`` /Script/DMXFixtures.DMXFixtureComponent:GetSupportedDMXAttributes ``

## `` DMXFixtureComponent:GetTextureCenterColors ``

Считывает цвет пикселя в середине каждой "текстуры" и выводит линейные цвета.
Обратите внимание, что при считывании цвета эта функция блокирует графический процессор и вызывается медленно, даже если обновление TextureResource не включено.

`` /Script/DMXFixtures.DMXFixtureComponent:GetTextureCenterColors ``

## `` DMXFixtureComponent:Initialize ``

Инициализирует компонент

`` /Script/DMXFixtures.DMXFixtureComponent:Initialize ``

## `` DMXFixtureComponent:InitializeComponent ``

Вызывается для инициализации компонента в схемах

`` /Script/DMXFixtures.DMXFixtureComponent:InitializeComponent ``

## `` DMXFixtureComponent:InterpolateComponent ``

Вызывается в каждом такте, когда включена интерполяция, для расчёта следующего значения

`` /Script/DMXFixtures.DMXFixtureComponent:InterpolateComponent ``

## `` DMXFixtureComponentColor:SetColorNoInterp ``

Устанавливает цвет компонента. Учтите, что цвет компонента светильника DMX не поддерживает интерполяцию

`` /Script/DMXFixtures.DMXFixtureComponentColor:SetColorNoInterp ``

## `` DMXFixtureComponentDouble:GetDMXInterpolatedStep ``

Получает дельта-значение интерполяции (шаг) для этого кадра

`` /Script/DMXFixtures.DMXFixtureComponentDouble:GetDMXInterpolatedStep ``

## `` DMXFixtureComponentDouble:GetDMXInterpolatedValue ``

Получает текущее интерполированное значение

`` /Script/DMXFixtures.DMXFixtureComponentDouble:GetDMXInterpolatedValue ``

## `` DMXFixtureComponentDouble:GetDMXTargetValue ``

Получает целевое значение, к которому интерполируется компонент

`` /Script/DMXFixtures.DMXFixtureComponentDouble:GetDMXTargetValue ``

## `` DMXFixtureComponentDouble:IsDMXInterpolationDone ``

True, если достигнуто целевое значение и интерполяция не требуется

`` /Script/DMXFixtures.DMXFixtureComponentDouble:IsDMXInterpolationDone ``

## `` DMXFixtureComponentDouble:SetChannel1ValueNoInterp ``

Задаёт первое значение второго канала. При включённой интерполяции эта функция должна вызываться до тех пор, пока не будет достигнуто заданное значение, в противном случае она будет вызвана только один раз

`` /Script/DMXFixtures.DMXFixtureComponentDouble:SetChannel1ValueNoInterp ``

## `` DMXFixtureComponentDouble:SetChannel2ValueNoInterp ``

Задаёт второе значение второго канала. При включённой интерполяции эта функция должна вызываться до тех пор, пока не будет достигнуто заданное значение, в противном случае она будет вызвана только один раз

`` /Script/DMXFixtures.DMXFixtureComponentDouble:SetChannel2ValueNoInterp ``

## `` DMXFixtureComponentSingle:GetDMXInterpolatedStep ``

Получает дельта-значение интерполяции (шаг) для этого кадра

`` /Script/DMXFixtures.DMXFixtureComponentSingle:GetDMXInterpolatedStep ``

## `` DMXFixtureComponentSingle:GetDMXInterpolatedValue ``

Получает текущее интерполированное значение

`` /Script/DMXFixtures.DMXFixtureComponentSingle:GetDMXInterpolatedValue ``

## `` DMXFixtureComponentSingle:GetDMXTargetValue ``

Получает целевое значение, к которому интерполируется компонент

`` /Script/DMXFixtures.DMXFixtureComponentSingle:GetDMXTargetValue ``

## `` DMXFixtureComponentSingle:IsDMXInterpolationDone ``

True, если достигнуто целевое значение и интерполяция не требуется

`` /Script/DMXFixtures.DMXFixtureComponentSingle:IsDMXInterpolationDone ``

## `` DMXFixtureComponentSingle:SetValueNoInterp ``

Вызывается для задания значения. При включённой интерполяции эта функция вызывается плагином до тех пор, пока не будет достигнуто целевое значение, в противном случае она будет вызвана только один раз.

`` /Script/DMXFixtures.DMXFixtureComponentSingle:SetValueNoInterp ``

