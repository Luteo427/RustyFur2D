# ShaderInclude

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ShaderInclude.xml)

Фрагмент кода шейдера, который необходимо включить в [Shader](type-Shader.md) с помощью `#include`.

Файл включения шейдера, сохраненный с расширением `.gdshaderinc`. Этот класс позволяет вам определить пользовательский фрагмент шейдера, который может быть включен в [Shader](type-Shader.md), используя директиву препроцессора `#include`, за которой следует путь к файлу (например, `#include "res://shader_lib.gdshaderinc"`). Фрагмент не обязательно должен быть допустимым шейдером сам по себе.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Shader preprocessor](../manual/tutorials/shaders/shader_reference/shader_preprocessor.html)

## Свойства

<a id="entry-f1199931f696be"></a>

### `code`

Тип `String` · Запись `set_code` · Чтение `get_code` · По умолчанию `""`

Возвращает код включаемого файла шейдера. Возвращаемый текст — это то, что написал пользователь, а не полный сгенерированный код, используемый внутри.

## Дополнительные методы в дампе Windows

<a id="entry-3f09dc035389ea"></a>

### `set_code(code: String) → void`

[shader_include.cpp, строка 41](../source/scene/0bbc8dae61a28e.html#f1)

Записывает значение свойства `code`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fbc8f691f0b11f"></a>

### `get_code() → String`

[shader_include.cpp, строка 71](../source/scene/0bbc8dae61a28e.html#f2)

Возвращает значение свойства `code`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/shader_include.cpp](../source/scene/0bbc8dae61a28e.html)
