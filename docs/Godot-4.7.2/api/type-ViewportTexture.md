# ViewportTexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ViewportTexture.xml)

Предоставляет содержимое [Viewport](type-Viewport.md) в виде динамической текстуры.

[ViewportTexture](type-ViewportTexture.md) предоставляет содержимое [Viewport](type-Viewport.md) в виде динамической [Texture2D](type-Texture2D.md). Это можно использовать для объединения рендеринга узлов [Control](type-Control.md), [Node2D](type-Node2D.md) и [Node3D](type-Node3D.md). Например, вы можете использовать эту текстуру для отображения 3D-сцены внутри [TextureRect](type-TextureRect.md) или 2D-наложения в [Sprite3D](type-Sprite3D.md).
Чтобы получить [ViewportTexture](type-ViewportTexture.md) в коде, используйте `Viewport.get_texture` целевого окна просмотра.
**Примечание:** [ViewportTexture](type-ViewportTexture.md) всегда локален для своей сцены (см. `Resource.resource_local_to_scene`). Если корневой элемент сцены не готов, он может вернуть некорректные данные (см. `Node.ready`).
**Примечание:** Создание сцен, содержащих [ViewportTexture](type-ViewportTexture.md) высокого разрешения, может вызвать заметные подтормаживания.
**Примечание:** При использовании [Viewport](type-Viewport.md) с параметром `Viewport.use_hdr_2d`, установленным в `true`, возвращаемая текстура будет представлять собой HDR-изображение, использующее линейное кодирование. При непосредственном отображении на экране оно может выглядеть темнее обычного. Для преобразования в нелинейное кодирование sRGB можно выполнить следующие действия:


```
img.convert(Image.FORMAT_RGBA8)
img.linear_to_srgb()
```


**Примечание:** Некоторые узлы, такие как [Decal](type-Decal.md), [Light3D](type-Light3D.md) и [PointLight2D](type-PointLight2D.md), не поддерживают прямое использование [ViewportTexture](type-ViewportTexture.md). Чтобы использовать данные текстуры из [ViewportTexture](type-ViewportTexture.md) в этих узлах, необходимо создать [ImageTexture](type-ImageTexture.md), вызвав `Texture2D.get_image` для [ViewportTexture](type-ViewportTexture.md) и передав результат в `ImageTexture.create_from_image`. Это преобразование является медленной операцией, поэтому его не следует выполнять каждый кадр.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [GUI in 3D Viewport Demo](https://godotengine.org/asset-library/asset/2807)
- [3D in 2D Viewport Demo](https://godotengine.org/asset-library/asset/2804)
- [2D in 3D Viewport Demo](https://godotengine.org/asset-library/asset/2803)
- [3D Resolution Scaling Demo](https://godotengine.org/asset-library/asset/2805)

## Свойства

<a id="entry-1018386f1ef07a"></a>

### `viewport_path`

Тип `NodePath` · Запись `set_viewport_path_in_scene` · Чтение `get_viewport_path_in_scene` · По умолчанию `NodePath("")`

Путь к узлу [Viewport](type-Viewport.md) для отображения. Это относительно локального корня сцены (см. `Resource.get_local_scene`), **не** к узлам, которые используют эту текстуру.
**Примечание:** В редакторе этот путь автоматически обновляется, когда целевой viewport или один из его предков переименовывается или перемещается. Во время выполнения этот путь может не обновляться автоматически, если корень сцены не может быть найден.

## Дополнительные методы в дампе Windows

<a id="entry-93e1d5b4eff1d1"></a>

### `set_viewport_path_in_scene(path: NodePath) → void`

[viewport.cpp, строка 128](../source/scene/7d37141bff1285.html#f2)

Записывает значение свойства `viewport_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f037c3b11da71"></a>

### `get_viewport_path_in_scene() → NodePath`

[viewport.cpp, строка 147](../source/scene/7d37141bff1285.html#f3)

Возвращает значение свойства `viewport_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/main/viewport.cpp](../source/scene/7d37141bff1285.html)
