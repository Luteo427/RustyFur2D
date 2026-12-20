# AudioEffectBandLimitFilter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffectFilter](type-AudioEffectFilter.md) → [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectBandLimitFilter.xml)

Добавляет фильтр ограничения полосы частот на аудиошину.

Фильтр с ограничением полосы пропускания ослабляет частоты на уровне `AudioEffectFilter.cutoff_hz` и пропускает частоты за пределами порогового значения без изменений. Это более широкая и слабая версия [AudioEffectNotchFilter](type-AudioEffectNotchFilter.md) и противоположность [AudioEffectBandPassFilter](type-AudioEffectBandPassFilter.md).
Этот фильтр можно использовать, чтобы дать больше пространства для воспроизведения других звуков на этой частоте.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Реализация в исходниках

- [servers/audio/effects/audio_effect_filter.h](../source/servers/8572abb2db4576.html)
