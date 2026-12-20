# AudioEffectBandPassFilter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffectFilter](type-AudioEffectFilter.md) → [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectBandPassFilter.xml)

Добавляет полосовой фильтр на аудиошину.

Полосовой фильтр пропускает частоты в диапазоне `AudioEffectFilter.cutoff_hz` без изменений и ослабляет частоты за пределами порогового значения. Он является противоположностью [AudioEffectBandLimitFilter](type-AudioEffectBandLimitFilter.md) и [AudioEffectNotchFilter](type-AudioEffectNotchFilter.md).
Этот фильтр можно использовать для эмуляции звуков, исходящих из слабых динамиков.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Реализация в исходниках

- [servers/audio/effects/audio_effect_filter.h](../source/servers/8572abb2db4576.html)
