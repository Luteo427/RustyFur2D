# AudioEffectEQ

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectEQ.xml)

Базовый класс для аудиоэквалайзеров (EQ). Предоставляет вам контроль над частотами.
Используйте его для создания пользовательского эквалайзера, если [AudioEffectEQ6](type-AudioEffectEQ6.md), [AudioEffectEQ10](type-AudioEffectEQ10.md) или [AudioEffectEQ21](type-AudioEffectEQ21.md) не соответствуют вашим потребностям.

Эквалайзер позволяет управлять усилением частот во всем спектре, регулируя их по полосам. Полоса — это точка в частотном спектре, и каждая полоса представляет собой деление спектра, которое можно регулировать.
Используйте эквалайзеры для компенсации существующих недостатков в звуке, освобождения места для других элементов или удаления нежелательных частот. Эквалайзеры AudioEffectEQ полезны на мастер-шине для балансировки всего микса или придания ему большей выразительности. Они также полезны при запуске игры на мобильном устройстве, позволяя настроить микс под тип динамиков (их можно отключить при подключении наушников).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Методы

<a id="entry-5141cbb0df60a9"></a>

### `get_band_count() → int`

[audio_effect_eq.cpp, строка 90](../source/servers/449f96470cf13f.html#f4)

Модификаторы `const`

Возвращает количество полос эквалайзера.

<a id="entry-6b071a5cf8a0e3"></a>

### `get_band_gain_db(band_idx: int) → float`

[audio_effect_eq.cpp, строка 84](../source/servers/449f96470cf13f.html#f3)

Модификаторы `const`

Возвращает усиление полосы по указанному индексу в дБ.

<a id="entry-65000afe51425b"></a>

### `set_band_gain_db(band_idx: int, volume_db: float) → void`

[audio_effect_eq.cpp, строка 79](../source/servers/449f96470cf13f.html#f2)

Устанавливает усиление полосы по указанному индексу в дБ.

## Реализация в исходниках

- [servers/audio/effects/audio_effect_eq.cpp](../source/servers/449f96470cf13f.html)
