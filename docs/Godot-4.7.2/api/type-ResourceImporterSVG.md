# ResourceImporterSVG

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ResourceImporter](type-ResourceImporter.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ResourceImporterSVG.xml)

Импортирует SVG-файл как автоматически масштабируемую текстуру для использования в элементах пользовательского интерфейса и 2D-рендеринге.

Этот импортер импортирует ресурсы [DPITexture](type-DPITexture.md). См. также [ResourceImporterTexture](type-ResourceImporterTexture.md) и [ResourceImporterImage](type-ResourceImporterImage.md).

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-21e16af52e7229"></a>

### `base_scale`

Тип `float` · По умолчанию `1.0`

Масштаб текстуры. `1.0` — исходный размер SVG. Более высокие значения приводят к увеличению размера изображения.

<a id="entry-410466ebd5a997"></a>

### `color_map`

Тип `Dictionary` · По умолчанию `{}`

Если установлено, переназначает цвета текстуры в соответствии с картой [Color](type-Color.md)-[Color](type-Color.md).

<a id="entry-642820b3fafd9d"></a>

### `compress`

Тип `bool` · По умолчанию `true`

Если `true`, используется сжатие без потерь для исходного SVG.

<a id="entry-cf20acfdc92247"></a>

### `fix_alpha_border`

Тип `bool` · По умолчанию `false`

Если `true`, пиксели одного и того же окружающего цвета переходят из прозрачных областей в непрозрачные. Для текстур, отображаемых с помощью билинейной фильтрации, это помогает уменьшить эффект контура при экспорте изображений из графического редактора.

<a id="entry-b6f22f62cca907"></a>

### `premult_alpha`

Тип `bool` · По умолчанию `false`

Альтернативой исправлению затемненных границ с помощью `fix_alpha_border` является использование предварительно умноженного альфа-канала. Включив эту опцию, текстура будет преобразована в этот формат. Для корректного отображения текстуры с предварительно умноженным альфа-каналом требуются определенные материалы:
- В 2D необходимо создать и настроить [CanvasItemMaterial](type-CanvasItemMaterial.md) для использования режима смешивания `CanvasItemMaterial.BLEND_MODE_PREMULT_ALPHA` для [CanvasItem](type-CanvasItem.md), использующих эту текстуру. В пользовательских шейдерах `canvas_item` следует использовать `render_mode blend_premul_alpha;`.
- В 3D необходимо создать и настроить [BaseMaterial3D](type-BaseMaterial3D.md) для использования режима смешивания `BaseMaterial3D.BLEND_MODE_PREMULT_ALPHA` для материалов, использующих эту текстуру. В пользовательских `spatial` шейдерах следует использовать параметр `render_mode blend_premul_alpha;`.

<a id="entry-bf0973fb712895"></a>

### `saturation`

Тип `float` · По умолчанию `1.0`

Переопределяет насыщенность текстуры.

## Реализация в исходниках

- [editor/import/resource_importer_svg.cpp](../source/editor/f443451b56bc63.html)
- [editor/import/resource_importer_svg.h](../source/editor/eba7203677d72e.html)
