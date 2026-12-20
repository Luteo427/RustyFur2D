# LandscapePatch

[Все модули](README.md)

## `` LandscapePatchComponent:AssignToLandscape ``

Пытается назначить врезку ландшафту
@param InLandscape Актор ландшафта, на котором должен быть применён компонент врезки. Передача актора null приводит к отмене назначения компонента врезки ландшафту
@param InEditLayerName Название слоя редактирования, на котором должен быть назначен компонент врезки. Название слоя на ландшафте должно присутствовать, и для успешного выполнения это должен быть слой редактирования врезки ландшафта
@return true, если врезка успешно назначена слою редактирования ландшафта (или отменено такое назначение)

`` /Script/LandscapePatch.LandscapePatchComponent:AssignToLandscape ``

## `` LandscapePatchComponent:IsEnabled ``

@return Возвращает false, если врезка помечена как отключённая и поэтому не влияет на ландшафт.

`` /Script/LandscapePatch.LandscapePatchComponent:IsEnabled ``

## `` LandscapePatchComponent:SetIsEnabled ``

Позволяет отключить патч, чтобы он больше не влиял на ландшафт. Пригодится,
когда удаление патча нежелательно — обычно когда отключение является временным.

`` /Script/LandscapePatch.LandscapePatchComponent:SetIsEnabled ``

## `` LandscapePatchManager:MigrateToPrioritySystemAndDelete ``

Переместить любые врезки из списка врезок прошлых версий для прямой привязки к слою редактирования
и удалить диспетчер врезок. При это пользователю будет выведено всплывающее окно, если существует
неочищенная ссылка на диспетчер (такой ссылки не должно существовать).

`` /Script/LandscapePatch.LandscapePatchManager:MigrateToPrioritySystemAndDelete ``

## `` LandscapeTexturePatch:CreateWeightPatch ``

По умолчанию слой добавляется с режимом источника, установленным как динамическая текстура.

`` /Script/LandscapePatch.LandscapeTexturePatch:CreateWeightPatch ``

## `` LandscapeTexturePatch:DisableAllWeightPatches ``

Устанавливает для режима источника всех патчей веса значение "Нет".

`` /Script/LandscapePatch.LandscapeTexturePatch:DisableAllWeightPatches ``

## `` LandscapeTexturePatch:GetFullUnscaledWorldSize ``

При использовании внутренней текстуры задаёт размер патча в мире в немасштабированных координатах мира
с учётом UnscaledCoverage и разрешения текстуры (т. е. добавляет полпикселя вокруг UnscaledCoverage).
Не отражает разрешение используемых текстурных ресурсов (если режим источника — текстурный ресурс для
патчей высоты/веса).

`` /Script/LandscapePatch.LandscapeTexturePatch:GetFullUnscaledWorldSize ``

## `` LandscapeTexturePatch:GetHeightAlphaRenderTarget ``

Получает внутреннюю цель рендеринга значения альфа высоты, если для режима источника этого значения задана «Динамическая текстура с текстурой»

Что следует настроить при использовании внутренней цели рендеринга:
- Соответствующий размер текстуры должен быть задан с помощью SetResolution. Если границы врезки уже
 установлены, вы можете определить разрешение на основе границ и разрешения ландшафта с помощью
  GetInitResolutionFromLandscape()
- По умолчанию для альфа-канала используется RenderTargetFormat RTF_R8. Свойство AlphaTextureChannel задаёт единственный цветовой канал,
 в котором хранятся данные альфа

@param bMarkDirty Если true, помечает содержащий пакет как изменённый, поскольку предполагается,
 что в цель рендеринга выполняется запись. Можно установить значение false, если запись в динамическую текстуру не ведётся.

`` /Script/LandscapePatch.LandscapeTexturePatch:GetHeightAlphaRenderTarget ``

## `` LandscapeTexturePatch:GetHeightRenderTarget ``

Получает динамическую текстуру внутренней высоты, если выбран режим источника "Динамическая текстура с текстурой" (Texture Backed Render Target).

Элементы, которые должны быть настроены при использовании внутренней динамической текстуры:
- SetHeightSourceMode следовало вызвать посредством TextureBackedRenderTarget.
- Соответствующий размер текстуры следовало установить с помощью SetResolution. Если границы врезки уже
 установлены, вы можете определить разрешение на основе границ и разрешения ландшафта с помощью
 GetInitResolutionFromLandscape().
- SetHeightRenderTargetFormat следовало вызвать с желаемым форматом. В частности, если используется
 альфа-канал, формат должен содержать альфа-канал (и SetUseAlphaChannelForHeight следовало
 вызвать посредством "true").

Кроме того, вам может потребоваться вызвать SetHeightEncodingMode, SetHeightEncodingSettings и SetZeroHeightMeaning
в зависимости от того, как вы хотите интерпретировать записываемые данные. Этот раздел не ограничивается использованием внутренней динамической
текстуры, так как вам, вероятно, придётся сделать это и с режимом источника TextureAsset.

@param bMarkDirty Если true, помечает содержащий пакет как несохранённый, поскольку, вероятно,
 ведётся запись в динамическую текстуру. Можно установить значение false, если запись в динамическую текстуру не ведётся.

`` /Script/LandscapePatch.LandscapeTexturePatch:GetHeightRenderTarget ``

## `` LandscapeTexturePatch:GetHeightSourceMode ``

Функции, связанные с высотой:

`` /Script/LandscapePatch.LandscapeTexturePatch:GetHeightSourceMode ``

## `` LandscapeTexturePatch:GetInitResolutionFromLandscape ``

Предоставляет
необходимое разрешение для врезки ландшафта, исходя из разрешения ландшафта, текущего охвата врезки и множителя разрешения ландшафта. Определяет количество пикселей на ландшафте,
которые будут в регионе этого размера, а затем использует множитель разрешения для получения результата.

@return Возвращает значение true, если успешно (может завершиться с ошибкой, если, например, ландшафт не установлен)

`` /Script/LandscapePatch.LandscapeTexturePatch:GetInitResolutionFromLandscape ``

## `` LandscapeTexturePatch:GetPatchToWorldTransform ``

Получает преобразование из врезки в мир. Преобразование основано на преобразовании
компонента, но с корректировкой вращения для выравнивания по ландшафту.
При этом вращение относительно ландшафта производится только в горизонтальной плоскости.

`` /Script/LandscapePatch.LandscapeTexturePatch:GetPatchToWorldTransform ``

## `` LandscapeTexturePatch:GetResolution ``

Получает размер (в пикселях) внутренних текстур, используемых врезкой. Не отражает разрешение
каких-либо используемых текстурных ресурсов (если режим источника — текстурный ресурс).

`` /Script/LandscapePatch.LandscapeTexturePatch:GetResolution ``

## `` LandscapeTexturePatch:GetUnscaledCoverage ``

Указывает размер врезки с исходным масштабом (т. е. до применения преобразования врезки) в координатах мира, измеренный между
центрами крайних пикселей. Это диапазон, в пределах которого билинейная интерполяция
всегда имеет правильные значения, так что область за пределами этого центрального участка в текстуре не влияет на
ландшафт.

`` /Script/LandscapePatch.LandscapeTexturePatch:GetUnscaledCoverage ``

## `` LandscapeTexturePatch:GetWeightPatchAlphaRenderTarget ``

Получает внутреннюю динамическую структуру альфа-канала врезки карты весов, если для режима источника альфа-канала врезки карты весов установлено значение Texture Backed Render Target
Возвращает ссылку на динамическую структуру альфа-канала карты весов по умолчанию (общую), если только заданная врезка карты весов не переопределяет настройки альфа-канала по умолчанию

- По умолчанию для альфа-канала используется RenderTargetFormat RTF_R8. Свойство AlphaTextureChannel задаёт единственный цветовой канал,
 в котором хранятся данные альфа

@param bMarkDirty Если true, помечает содержащий пакет как изменённый, поскольку предполагается,
 что в цель рендеринга выполняется запись. Можно установить значение false, если запись в динамическую текстуру не ведётся.

`` /Script/LandscapePatch.LandscapeTexturePatch:GetWeightPatchAlphaRenderTarget ``

## `` LandscapeTexturePatch:GetWeightPatchRenderTarget ``

@param bMarkDirty Если true, помечает содержащий пакет как несохранённый, поскольку, вероятно,
 ведётся запись в динамическую текстуру. Можно установить значение false, если запись в динамическую текстуру не ведётся.

`` /Script/LandscapePatch.LandscapeTexturePatch:GetWeightPatchRenderTarget ``

## `` LandscapeTexturePatch:RequestReinitializeHeight ``

Учитывая текущие настройки инициализации, повторно инициализирует врезку высоты.

`` /Script/LandscapePatch.LandscapeTexturePatch:RequestReinitializeHeight ``

## `` LandscapeTexturePatch:ResetHeightEncodingMode ``

Работает аналогично SetSourceEncodingMode, но сбрасывает ZeroInEncoding, WorldSpaceEncodingScale и формат высоты динамической текстуры
на специфические для режима значения по умолчанию.

`` /Script/LandscapePatch.LandscapeTexturePatch:ResetHeightEncodingMode ``

## `` LandscapeTexturePatch:SetBlendMode ``

Определяет, как вставка высоты смешивается с существующим ландшафтом.

`` /Script/LandscapePatch.LandscapeTexturePatch:SetBlendMode ``

## `` LandscapeTexturePatch:SetHeightAlphaSourceMode ``

Изменяет исходный режим данных альфа-канала врезки высоты. В настоящее время API-интерфейс не даёт никаких гарантий инициализации
новых данных источника альфа-канала. Например, при первом переключении на внутреннюю цель отрисовки данные этой цели
могут не инициализироваться.

`` /Script/LandscapePatch.LandscapeTexturePatch:SetHeightAlphaSourceMode ``

## `` LandscapeTexturePatch:SetHeightAlphaTextureChannel ``

Задаёт цветовой канал врезки текстуры альфа-канала высоты
@param InTextureChannel Цветовой канал текстуры, используемый для альфа-канала высоты
@param bAlwaysMarkDirty Пометить пакет как нескомпилированный при изменении свойства канала

`` /Script/LandscapePatch.LandscapeTexturePatch:SetHeightAlphaTextureChannel ``

## `` LandscapeTexturePatch:SetHeightAlphaTextureTransform ``

Задаёт преобразование UV-развёртки с текстурой альфа-канала высоты. Преобразование применяется относительно UVSpace, если для свойства структуры bInWorldSpaceScale не задано true
@param InTextureTransform Преобразование текстуры альфа-канала высоты
@param bAlwaysMarkDirty Пометить пакет как нескомпилированный при изменениях преобразования альфа-канала

`` /Script/LandscapePatch.LandscapeTexturePatch:SetHeightAlphaTextureTransform ``

## `` LandscapeTexturePatch:SetHeightEncodingMode ``

Устанавливает режим кодирования высот для врезки, который определяющий преобразования сохранённых во врезке
значений в высоты при применении к ландшафту.

`` /Script/LandscapePatch.LandscapeTexturePatch:SetHeightEncodingMode ``

## `` LandscapeTexturePatch:SetHeightEncodingSettings ``

Установить параметры, определяющие, как значения во врезке транслируются в неровностей. Используется только
в том случае, если не используется режим кодирования NativePackedHeight, в котором значения уже
находятся в том же пространстве, что и карта неровностей ландшафта.

`` /Script/LandscapePatch.LandscapeTexturePatch:SetHeightEncodingSettings ``

## `` LandscapeTexturePatch:SetHeightSourceMode ``

Изменяет режим источника. В настоящее время API-интерфейс не даёт никаких гарантий инициализации
новых данных источника. Например, при первом переключении на внутреннюю цель отрисовки данные этой цели
могут не инициализироваться.

`` /Script/LandscapePatch.LandscapeTexturePatch:SetHeightSourceMode ``

## `` LandscapeTexturePatch:SetHeightTextureAsset ``

Устанавливает текстуру, используемую для высоты, когда режим источника высоты установлен на ресурс текстуры. Следует учесть, что
виртуальные текстуры не поддерживаются.

`` /Script/LandscapePatch.LandscapeTexturePatch:SetHeightTextureAsset ``

## `` LandscapeTexturePatch:SetHeightTextureChannel ``

Задаёт цветовой канал текстуры высоты. Канал текстуры ограничен, если источник высоты — это внутренние данные, либо если кодировка высоты — это исходная скомпонованная высота (подразумевает каналы RG)
@param InTextureChannel Цветовой канал используемой текстуры
@param bAlwaysMarkDirty Пометить пакет как нескомпилированный при изменении свойства канала

`` /Script/LandscapePatch.LandscapeTexturePatch:SetHeightTextureChannel ``

## `` LandscapeTexturePatch:SetHeightTextureTransform ``

Задаёт преобразование UV-развёртки с текстурой высоты. Преобразование применяется относительно пространства UV-развёртки, если для свойства структуры bInWorldSpaceScale не задано true
@param InTextureTransform Преобразование текстуры высоты
@param bAlwaysMarkDirty Пометить пакет как нескомпилированный при изменениях преобразования

`` /Script/LandscapePatch.LandscapeTexturePatch:SetHeightTextureTransform ``

## `` LandscapeTexturePatch:SetResolution ``

Устанавливает разрешение используемой в данный момент внутренней текстуры или динамической текстуры. Не оказывает влияния,
если для режима источника установлен внешний ресурс текстуры.

@return Возвращает True, если успешно.

`` /Script/LandscapePatch.LandscapeTexturePatch:SetResolution ``

## `` LandscapeTexturePatch:SetUnscaledCoverage ``

Задать охват вставки (описание см. в GetUnscaledCoverage).

`` /Script/LandscapePatch.LandscapeTexturePatch:SetUnscaledCoverage ``

## `` LandscapeTexturePatch:SetWeightPatchAlphaSourceMode ``

Задаёт режим источника альфа-канала врезки веса по умолчанию для всех врезок веса или переопределяет источник для конкретной врезки веса
@param InWeightmapLayerName Название слоя карты значений веса для установки режима альфа-канала. Переопределяет конкретный слой или задаёт режим источника по умолчанию, если имя не указано
@param InSourceMode Режим источника альфа-канала
@param bInOverrideAlpha Задаёт флаг переопределения слоя карты значений веса. Если false, слой карты значений веса сбросится до режима источника по умолчанию
@param bAlwaysMarkDirty Отмечает пакет как нескомпилированный при изменении свойств

`` /Script/LandscapePatch.LandscapeTexturePatch:SetWeightPatchAlphaSourceMode ``

## `` LandscapeTexturePatch:SetWeightPatchAlphaTextureAsset ``

Задаёт ресурс текстуры альфа-канала врезки веса по умолчанию для всех врезок веса или переопределяет текстуру для конкретной врезки веса
@param InWeightmapLayerName Название слоя карты значений веса для установки альфа-канала текстуры. Переопределяет конкретный слой или задаёт текстуру по умолчанию, если для имени установлено значение "Нет"
@param InTexture Текстура альфа-канала, которую будет использовать карта значений веса
@param bInOverrideAlpha задаёт флаг переопределения слоя карты значений веса. Если false, слой карты значений веса сбросится до текстуры альфа-канала по умолчанию
@param bAlwaysMarkDirty Отмечает пакет как нескомпилированный при изменении свойств

`` /Script/LandscapePatch.LandscapeTexturePatch:SetWeightPatchAlphaTextureAsset ``

## `` LandscapeTexturePatch:SetWeightPatchAlphaTextureChannel ``

Задаёт канал цвета врезки текстуры для всех врезок веса или задаёт канал текстуры для конкретного переопределения альфа-канала врезки веса
@param InWeightmapLayerName Название слоя карты значений веса для установки альфа-канала текстуры. Переопределяет конкретный слой или задаёт канал текстуры по умолчанию, если для имени установлено значение "Нет"
@param InTextureChannel Канал текстуры, который будет использовать альфа-маска
@param bInOverrideAlpha задаёт флаг переопределения слоя карты значений веса. Если false, слой карты значений веса сбросится до альфа-канала по умолчанию
@param bAlwaysMarkDirty Отмечает пакет как нескомпилированный при изменении свойств

`` /Script/LandscapePatch.LandscapeTexturePatch:SetWeightPatchAlphaTextureChannel ``

## `` LandscapeTexturePatch:SetWeightPatchAlphaTextureTransform ``

Задаёт преобразование UV-развёртки с альфа-каналом текстуры веса. Преобразование применяется относительно UVSpace, если для свойства структуры bInWorldSpaceScale не задано true
@param InWeightmapLayerName Название слоя карты значений веса для установки преобразования текстуры
@param InTextureTransform Преобразование текстуры альфа-канала веса
@param bAlwaysMarkDirty Отмечает пакет как нескомпилированный при изменении преобразования альфа-канала

`` /Script/LandscapePatch.LandscapeTexturePatch:SetWeightPatchAlphaTextureTransform ``

## `` LandscapeTexturePatch:SetWeightPatchTextureChannel ``

Задаёт врезку веса для конкретного цветового канала врезки текстуры
@param InWeightmapLayerName Название слоя карты значений веса для установки канала текстуры
@param InTextureChannel Канал текстуры, которую будет использовать врезка веса
@param bAlwaysMarkDirty Пометка пакета как нескомпилированного при изменении свойства

`` /Script/LandscapePatch.LandscapeTexturePatch:SetWeightPatchTextureChannel ``

## `` LandscapeTexturePatch:SetWeightPatchTextureTransform ``

Задаёт преобразование UV-развёртки с текстурой веса. Преобразование применяется относительно UVSpace, если для свойства структуры bInWorldSpaceScale не задано true
@param InWeightmapLayerName Название слоя карты значений веса для установки преобразования текстуры
@param InTextureTransform Преобразование текстуры веса
@param bAlwaysMarkDirty Отмечает пакет как нескомпилированный при изменении преобразования

`` /Script/LandscapePatch.LandscapeTexturePatch:SetWeightPatchTextureTransform ``

## `` LandscapeTexturePatch:SetZeroHeightMeaning ``

Установить, как интерпретируется нулевая высота, см. комментарии в ELandscapeTextureHeightPatchZeroHeightMeaning.

`` /Script/LandscapePatch.LandscapeTexturePatch:SetZeroHeightMeaning ``

## `` LandscapeTexturePatch:SnapToLandscape ``

Настраивает вращение вставки так, чтобы её ориентация соответствовала углам, кратным 90 градусам, относительно ландшафта,
изменяет UnscaledPatchCoverage так, чтобы она стала кратной размеру квадрата ландшафта, и
корректирует расположение вставки так, чтобы границы зоны её охвата находились на ближайших
вершинах ландшафта.
Обратите внимание, что данная настройка не изменяет разрешение текстуры вставки, поэтому вершины
ландшафта внутри вставки могут не всегда совпадать с центрами пикселей текстурной вставки
(если разрешения не кратны друг другу).

`` /Script/LandscapePatch.LandscapeTexturePatch:SnapToLandscape ``

