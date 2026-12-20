# AudioEffectLowShelfFilter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffectFilter](type-AudioEffectFilter.md) → [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectLowShelfFilter.xml)

Добавляет низкочастотный фильтр к аудиошине.

Фильтр "нижнего регистра" регулирует усиление всех частот ниже `AudioEffectFilter.cutoff_hz`.
Этот фильтр можно использовать для регулировки "силы" звука, увеличивая или уменьшая его низкие частоты.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Реализация в исходниках

- [servers/audio/effects/audio_effect_filter.h](../source/servers/8572abb2db4576.html)
