# AudioEffectEQ10

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffectEQ](type-AudioEffectEQ.md) → [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectEQ10.xml)

Добавляет 10-полосный эквалайзер к аудиошине.
Позволяет управлять частотами от 31 Гц до 16000 Гц. Каждая частота может модулироваться в диапазоне от -60 до +24 дБ.

Частотные диапазоны:
Полоса 1: 31 Гц
Полоса 2: 62 Гц
Полоса 3: 125 Гц
Полоса 4: 250 Гц
Полоса 5: 500 Гц
Полоса 6: 1000 Гц
Полоса 7: 2000 Гц
Полоса 8: 4000 Гц
Полоса 9: 8000 Гц
Полоса 10: 16000 Гц
См. также [AudioEffectEQ](type-AudioEffectEQ.md), [AudioEffectEQ6](type-AudioEffectEQ6.md), [AudioEffectEQ21](type-AudioEffectEQ21.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Реализация в исходниках

- [servers/audio/effects/audio_effect_eq.h](../source/servers/cdcdf2e830cca2.html)
