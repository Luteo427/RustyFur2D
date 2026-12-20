# AudioEffectSpectrumAnalyzerInstance

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffectInstance](type-AudioEffectInstance.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectSpectrumAnalyzerInstance.xml)

Запрашиваемый экземпляр [AudioEffectSpectrumAnalyzer](type-AudioEffectSpectrumAnalyzer.md).

Часть времени выполнения [AudioEffectSpectrumAnalyzer](type-AudioEffectSpectrumAnalyzer.md), которую можно использовать для запроса величины частотного диапазона на его хост-шине. 
Экземпляр этого класса можно получить с помощью `AudioServer.get_bus_effect_instance`.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)
- [Audio Spectrum Visualizer Demo](https://godotengine.org/asset-library/asset/2762)

## Методы

<a id="entry-0209095defe823"></a>

### `get_magnitude_for_frequency_range(from_hz: float, to_hz: float, mode: int = 1) → Vector2`

[audio_effect_spectrum_analyzer.cpp, строка 156](../source/servers/fc898f09b8d547.html#f3)

Модификаторы `const`

Аргумент `mode` · Перечисление `AudioEffectSpectrumAnalyzerInstance.MagnitudeMode`

Возвращает величину частот от `from_hz` до `to_hz` в линейной энергии как Vector2. Компонент `x` возвращаемого значения представляет левый стереоканал, а `y` представляет правый канал.
`mode` определяет, как будет обрабатываться диапазон частот.

## Константы и перечисления

<a id="entry-beeda10820133f"></a>

### `MAGNITUDE_AVERAGE`

Значение `0` · Перечисление `MagnitudeMode`

В качестве величины используйте среднее значение по всему диапазону частот.

<a id="entry-84ed0e8812c379"></a>

### `MAGNITUDE_MAX`

Значение `1` · Перечисление `MagnitudeMode`

В качестве величины используйте максимальное значение частотного диапазона.

## Реализация в исходниках

- [servers/audio/effects/audio_effect_spectrum_analyzer.cpp](../source/servers/fc898f09b8d547.html)
