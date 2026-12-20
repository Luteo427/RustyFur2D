# OpenXRBindingModifier

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRBindingModifier.xml)

Базовый класс модификатора привязки.

Базовый класс модификатора привязки. Подклассы реализуют различные модификаторы, которые изменяют способ обработки входных данных средой выполнения OpenXR.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-4bb3aa3d068627"></a>

### `_get_description() → String`

Модификаторы `virtual required const`

Верните описание этого класса, которое используется для строки заголовка редактора модификаторов привязки.

<a id="entry-8102a726ac76de"></a>

### `_get_ip_modification() → PackedByteArray`

Модификаторы `virtual required`

Возвращает данные, отправляемые в OpenXR при отправке предлагаемых взаимодействующих привязок, частью которых является этот модификатор.
**Примечание:** Данные должны быть совместимы со структурой `XrBindingModificationBaseHeaderKHR`.

## Реализация в исходниках

- [modules/openxr/action_map/openxr_binding_modifier.cpp](../source/modules/28a269203a6290.html)
