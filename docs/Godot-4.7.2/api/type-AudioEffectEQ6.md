# AudioEffectEQ6

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffectEQ](type-AudioEffectEQ.md) → [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectEQ6.xml)

Добавляет 6-полосный эквалайзер к аудиошине.
Позволяет управлять частотами от 32 Гц до 10000 Гц. Каждая частота может модулироваться в диапазоне от -60 до +24 дБ.

Частотные диапазоны:
Полоса 1: 32 Гц
Полоса 2: 100 Гц
Полоса 3: 320 Гц
Полоса 4: 1000 Гц
Полоса 5: 3200 Гц
Полоса 6: 10000 Гц
См. также [AudioEffectEQ](type-AudioEffectEQ.md), [AudioEffectEQ10](type-AudioEffectEQ10.md), [AudioEffectEQ21](type-AudioEffectEQ21.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Реализация в исходниках

- [servers/audio/effects/audio_effect_eq.h](../source/servers/cdcdf2e830cca2.html)
