# AudioEffect

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffect.xml)

Базовый класс для ресурсов аудиоэффектов.

Базовый [Resource](type-Resource.md) для каждого звукового эффекта. В редакторе звуковой эффект можно добавить к текущей схеме шины через панель «Аудио». Во время выполнения также можно управлять звуковыми эффектами с помощью `AudioServer.add_bus_effect`, `AudioServer.remove_bus_effect` и `AudioServer.get_bus_effect`.
При применении к шине звуковой эффект создает соответствующий [AudioEffectInstance](type-AudioEffectInstance.md). Этот экземпляр напрямую отвечает за управление звуком на основе свойств исходного звукового эффекта.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)
- [Audio Microphone Record Demo](https://godotengine.org/asset-library/asset/2760)

## Методы

<a id="entry-8dbe3143f0d5ab"></a>

### `_instantiate() → AudioEffectInstance`

Модификаторы `virtual required`

Переопределите этот метод, чтобы настроить [AudioEffectInstance](type-AudioEffectInstance.md), создаваемый при применении этого эффекта к шине на панели «Аудио» редактора или через `AudioServer.add_bus_effect`.


```
extends AudioEffect

@export var strength = 4.0

func _instantiate():
	var effect = CustomAudioEffectInstance.new()
	effect.base = self

	return effect
```


**Примечание:** Рекомендуется сохранить ссылку на оригинальный [AudioEffect](type-AudioEffect.md) в новом экземпляре. В зависимости от реализации это позволяет экземпляру эффекта прослушивать изменения во время выполнения и изменяться соответствующим образом.

## Реализация в исходниках

- [servers/audio/audio_effect.cpp](../source/servers/cf2c9e7fd8ad6a.html)
