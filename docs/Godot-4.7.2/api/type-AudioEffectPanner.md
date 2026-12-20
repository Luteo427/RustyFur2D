# AudioEffectPanner

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectPanner.xml)

Добавляет эффект панорамирования звука к аудиошине.
Панорамирует звук влево или вправо.

Определяет, какая часть аудиосигнала направляется в левый и правый каналы. Это помогает в пространственной обработке звука, выделяя звуки в миксе на отдельных участках.
[AudioStreamPlayer2D](type-AudioStreamPlayer2D.md) и [AudioStreamPlayer3D](type-AudioStreamPlayer3D.md) автоматически управляют панорамированием, следуя за местоположением источника звука на экране.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Свойства

<a id="entry-9b8f5b32b43cdf"></a>

### `pan`

Тип `float` · Запись `set_pan` · Чтение `get_pan` · По умолчанию `0.0`

Положение панорамирования. Отрицательные значения панорамируют звук влево, положительные — вправо. Значение может варьироваться от -1 до 1.

## Дополнительные методы в дампе Windows

<a id="entry-ab7fcd613711ac"></a>

### `set_pan(cpanume: float) → void`

[audio_effect_panner.cpp, строка 52](../source/servers/ee43e4170ca474.html#f2)

Записывает значение свойства `pan`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-48a028244d81e4"></a>

### `get_pan() → float`

[audio_effect_panner.cpp, строка 56](../source/servers/ee43e4170ca474.html#f3)

Возвращает значение свойства `pan`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/effects/audio_effect_panner.cpp](../source/servers/ee43e4170ca474.html)
