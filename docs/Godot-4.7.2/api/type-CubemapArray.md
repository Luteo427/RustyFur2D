# CubemapArray

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ImageTextureLayered](type-ImageTextureLayered.md) → [TextureLayered](type-TextureLayered.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CubemapArray.xml)

Массивы [Cubemap](type-Cubemap.md)-ы, хранящихся вместе и имеющих одну ссылку.

Массивы [CubemapArray](type-CubemapArray.md) состоят из массива [Cubemap](type-Cubemap.md). Как и [Cubemap](type-Cubemap.md), они состоят из нескольких текстур, количество которых должно быть кратно 6 (по одной на каждую грань куба).
Основное преимущество массивов [CubemapArray](type-CubemapArray.md) заключается в том, что к ним можно получить доступ из кода шейдера, используя одну ссылку на текстуру. Другими словами, вы можете передать несколько [Cubemap](type-Cubemap.md) в шейдер, используя один массив [CubemapArray](type-CubemapArray.md). Массивы [Cubemap](type-Cubemap.md) размещаются в соседних областях кэша на графическом процессоре, что делает массивы [CubemapArray](type-CubemapArray.md) наиболее эффективным способом хранения нескольких [Cubemap](type-Cubemap.md).
Godo использует массивы [CubemapArray](type-CubemapArray.md) для многих внутренних эффектов, включая [Sky](type-Sky.md), если параметру `ProjectSettings.rendering/reflections/sky_reflections/texture_array_reflections` присвоено значение `true`.
Чтобы создать такой файл текстуры самостоятельно, повторно импортируйте файлы изображений с помощью предустановок импорта редактора Godot. Чтобы создать CubemapArray из кода, используйте `mageTextureLayered.create_from_images` для экземпляра класса CubemapArray.
Ожидаемый порядок изображений: X+, X-, Y+, Y-, Z+, Z- (в системе координат Godot, таким образом, Y+ означает «вверх», а Z- — «вперёд»). Вы можете использовать один из следующих шаблонов в качестве основы:
- [2×3 cubemap template (default layout option)](https://raw.githubusercontent.com/godotengine/godot-docs/master/tutorials/assets_pipeline/img/cubemap_template_2x3.webp)
- [Шаблон кубической карты 3×2](https://raw.githubusercontent.com/godotengine/godot-docs/master/tutorials/assets_pipeline/img/cubemap_template_3x2.webp)
- [Шаблон кубической карты 1×6](https://raw.githubusercontent.com/godotengine/godot-docs/master/tutorials/assets_pipeline/img/cubemap_template_1x6.webp)
- [Шаблон кубической карты 6×1](https://raw.githubusercontent.com/godotengine/godot-docs/master/tutorials/assets_pipeline/img/cubemap_template_6x1.webp)
При использовании вертикального импорта по умолчанию (первый слой сверху) несколько слоёв накладываются друг на друга. В качестве альтернативы, в параметрах импорта можно выбрать горизонтальное расположение (первый слой слева).
**Примечание:** [CubemapArray](type-CubemapArray.md) не поддерживается в модуле Compatibility Reender из-за ограничений графического API.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-a79ce462386256"></a>

### `create_placeholder() → Resource`

[image_texture.cpp, строка 568](../source/scene/1eee8cbb1d8927.html#f59)

Модификаторы `const`

Создает версию-заполнитель этого ресурса ([PlaceholderCubemapArray](type-PlaceholderCubemapArray.md)).

## Реализация в исходниках

- [scene/resources/image_texture.cpp](../source/scene/1eee8cbb1d8927.html)
- [scene/resources/image_texture.h](../source/scene/1f1adac90a9d00.html)
