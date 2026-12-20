# AudioEffectHighPassFilter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffectFilter](type-AudioEffectFilter.md) → [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectHighPassFilter.xml)

Добавляет фильтр верхних частот к аудиошине.

Фильтр верхних частот ослабляет частоты ниже `AudioEffectFilter.cutoff_hz` и пропускает более высокие частоты без изменений.
Этот фильтр можно использовать для уменьшения «силы» звука и освобождения пространства для басов и ударных звуков в низкочастотном диапазоне.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Реализация в исходниках

- [servers/audio/effects/audio_effect_filter.h](../source/servers/8572abb2db4576.html)
