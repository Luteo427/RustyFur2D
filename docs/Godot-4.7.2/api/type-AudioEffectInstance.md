# AudioEffectInstance

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectInstance.xml)

Манипулирует получаемым звуком для достижения заданного эффекта.

Экземпляр аудиоэффекта управляет аудио, которое он получает для данного эффекта. Этот экземпляр автоматически создается [AudioEffect](type-AudioEffect.md) при добавлении его в шину и обычно не должен создаваться напрямую. При необходимости его можно получить во время выполнения с помощью `AudioServer.get_bus_effect_instance`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Методы

<a id="entry-84411611d3fa34"></a>

### `_process(src_buffer: const void*, r_dst_buffer: AudioFrame*, frame_count: int) → void`

Модификаторы `virtual required`

Вызывается [AudioServer](type-AudioServer.md) для обработки этого эффекта. Когда `_process_silence` не переопределен или возвращает `false`, этот метод вызывается только тогда, когда шина активна.
**Примечание:** Не имеет смысла переопределять этот метод в GDScript или C#. Только GDExtension может воспользоваться им.

<a id="entry-6f8f720e006fc6"></a>

### `_process_silence() → bool`

Модификаторы `virtual const`

Переопределить этот метод, чтобы настроить поведение обработки этого экземпляра эффекта.
Следует вернуть `true`, чтобы заставить [AudioServer](type-AudioServer.md) всегда вызывать `_process`, даже если шина была отключена или не может быть услышана иным образом.

## Реализация в исходниках

- [servers/audio/audio_effect.cpp](../source/servers/cf2c9e7fd8ad6a.html)
