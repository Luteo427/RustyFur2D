# AudioListener3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioListener3D.xml)

Переопределяет местоположение, откуда слышны звуки.

После добавления в дерево сцены и включения с помощью `make_current` этот узел переопределит местоположение, из которого слышны звуки. Это можно использовать для прослушивания из местоположения, отличного от [Camera3D](type-Camera3D.md).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-42d6de23dfe467"></a>

### `clear_current() → void`

[audio_listener_3d.cpp, строка 127](../source/scene/757dc02e11f647.html#f9)

Отключает прослушиватель, чтобы вместо него использовать прослушиватель текущей камеры.

<a id="entry-53f4c4b575c745"></a>

### `get_listener_transform() → Transform3D`

[audio_listener_3d.cpp, строка 113](../source/scene/757dc02e11f647.html#f7)

Модификаторы `const`

Возвращает глобальный ортонормализованный [Transform3D](type-Transform3D.md) слушателя.

<a id="entry-89d63b612c598d"></a>

### `is_current() → bool`

[audio_listener_3d.cpp, строка 139](../source/scene/757dc02e11f647.html#f10)

Модификаторы `const`

Возвращает `true`, если прослушиватель был сделан текущим с помощью `make_current`, `false` в противном случае.
**Примечание:** В дереве сцены может быть несколько AudioListener3D, помеченных как «текущий», но будет использоваться только тот, который был сделан текущим последним.

<a id="entry-e8366c52d808f1"></a>

### `make_current() → void`

[audio_listener_3d.cpp, строка 117](../source/scene/757dc02e11f647.html#f8)

Включает прослушиватель. Это переопределит прослушиватель текущей камеры.

## Свойства

<a id="entry-2a7f773a212121"></a>

### `doppler_tracking`

Тип `int` · Запись `set_doppler_tracking` · Чтение `get_doppler_tracking` · Перечисление `AudioListener3D.DopplerTracking` · По умолчанию `0`

Если не задано `DOPPLER_TRACKING_DISABLED`, этот прослушиватель будет имитировать [эффект Доплера](https://en.wikipedia.org/wiki/Doppler_effect) для объектов, изменённых в определённых методах `_process`.
**Примечание:** Эффект Доплера будет слышен на [AudioStreamPlayer3D](type-AudioStreamPlayer3D.md) только в том случае, если `AudioStreamPlayer3D.doppler_tracking` не задано как `AudioStreamPlayer3D.DOPPLER_TRACKING_DISABLED`.

## Константы и перечисления

<a id="entry-28b114f2156e5f"></a>

### `DOPPLER_TRACKING_DISABLED`

Значение `0` · Перечисление `DopplerTracking`

Отключает имитацию [эффекта Доплера](https://en.wikipedia.org/wiki/Doppler_effect) (по умолчанию).

<a id="entry-e05cdee7e46ab5"></a>

### `DOPPLER_TRACKING_IDLE_STEP`

Значение `1` · Перечисление `DopplerTracking`

Имитируйте [эффект Доплера](https://en.wikipedia.org/wiki/Doppler_effect), отслеживая положение объектов, изменяющееся в процессе `_process`. Изменения относительной скорости слушателя по отношению к этим объектам влияют на восприятие звука (изменяя `AudioStreamPlayer3D.pitch_scale` аудио).

<a id="entry-80c5d67a1d7fb9"></a>

### `DOPPLER_TRACKING_PHYSICS_STEP`

Значение `2` · Перечисление `DopplerTracking`

Симулируйте [эффект Доплера](https://en.wikipedia.org/wiki/Doppler_effect), отслеживая положение объектов, изменяющееся в процессе `_physics_process`. Изменения относительной скорости слушателя по отношению к этим объектам влияют на восприятие звука (изменяя `AudioStreamPlayer3D.pitch_scale` аудио).

## Дополнительные методы в дампе Windows

<a id="entry-df83381453cf29"></a>

### `set_doppler_tracking(mode: enum::AudioListener3D.DopplerTracking) → void`

[audio_listener_3d.cpp, строка 147](../source/scene/757dc02e11f647.html#f11)

Записывает значение свойства `doppler_tracking`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ba6457b4573f5"></a>

### `get_doppler_tracking() → enum::AudioListener3D.DopplerTracking`

[audio_listener_3d.cpp, строка 161](../source/scene/757dc02e11f647.html#f12)

Возвращает значение свойства `doppler_tracking`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/audio_listener_3d.cpp](../source/scene/757dc02e11f647.html)
