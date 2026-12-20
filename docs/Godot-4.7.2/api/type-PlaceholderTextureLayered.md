# PlaceholderTextureLayered

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [TextureLayered](type-TextureLayered.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PlaceholderTextureLayered.xml)

Класс-заполнитель для двумерного массива текстур.

Этот класс используется при загрузке проекта, который использует подкласс [TextureLayered](type-TextureLayered.md) в 2 условиях:
- При запуске проекта, экспортированного в режиме выделенного сервера, сохраняются только размеры текстуры (так как они могут использоваться для игровых целей или позиционирования других элементов). Это позволяет значительно уменьшить размер экспортируемого PCK.
- Когда этот подкласс отсутствует из-за использования другой версии движка или сборки (например, отключены модули).
**Примечание:** Это не предназначено для использования в качестве фактической текстуры для рендеринга. Не гарантируется, что она будет работать как текстура в шейдерах или материалах (например, при расчете UV).

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Свойства

<a id="entry-557e3943180548"></a>

### `layers`

Тип `int` · Запись `set_layers` · Чтение `get_layers` · По умолчанию `1`

Количество слоев в массиве текстур.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2i` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector2i(1, 1)`

Размер каждого слоя текстуры (в пикселях).

## Дополнительные методы в дампе Windows

<a id="entry-711be3c344d5c7"></a>

### `set_size(size: Vector2i) → void`

[placeholder_textures.cpp, строка 139](../source/scene/a8fef63d7c05ce.html#f21)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-99ef2bd0fa3bb0"></a>

### `get_size() → Vector2i`

[placeholder_textures.cpp, строка 144](../source/scene/a8fef63d7c05ce.html#f22)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ab89514fdc82c2"></a>

### `set_layers(layers: int) → void`

[placeholder_textures.cpp, строка 148](../source/scene/a8fef63d7c05ce.html#f23)

Записывает значение свойства `layers`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/placeholder_textures.cpp](../source/scene/a8fef63d7c05ce.html)
