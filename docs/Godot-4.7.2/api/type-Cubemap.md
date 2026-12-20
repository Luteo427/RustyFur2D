# Cubemap

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ImageTextureLayered](type-ImageTextureLayered.md) → [TextureLayered](type-TextureLayered.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Cubemap.xml)

Шесть квадратных текстур, представляющих грани куба. Обычно используются как скайбокс.

Кубическая карта состоит из 6 текстур, организованных в слои. Обычно они используются для имитации отражений в 3D-рендеринге (см. [ReflectionProbe](type-ReflectionProbe.md)). Ее можно использовать, чтобы заставить объект выглядеть так, как будто он отражает свое окружение. Обычно это обеспечивает гораздо лучшую производительность, чем другие методы отражения.
Этот ресурс обычно используется как униформа в пользовательских шейдерах. Несколько основных методов Godot используют ресурсы [Cubemap](type-Cubemap.md).
Чтобы создать такой файл текстуры самостоятельно, повторно импортируйте файлы изображений с помощью предустановок импорта редактора Godot. Чтобы создать Cubemap из кода, используйте `ImageTextureLayered.create_from_images` для экземпляра класса Cubemap.
Ожидаемый порядок изображений: X+, X-, Y+, Y-, Z+, Z- (в системе координат Godo, поэтому Y+ — «вверх», а Z- — «вперед»). Вы можете использовать один из следующих шаблонов в качестве основы:
- [2×3 cubemap template (default layout option)](https://raw.githubusercontent.com/godotengine/godot-docs/master/tutorials/assets_pipeline/img/cubemap_template_2x3.webp)
- [3×2 cubemap template](https://raw.githubusercontent.com/godotengine/godot-docs/master/tutorials/assets_pipeline/img/cubemap_template_3x2.webp)
- [1×6 cubemap template](https://raw.githubusercontent.com/godotengine/godot-docs/master/tutorials/assets_pipeline/img/cubemap_template_1x6.webp)
- [6×1 cubemap template](https://raw.githubusercontent.com/godotengine/godot-docs/master/tutorials/assets_pipeline/img/cubemap_template_6x1.webp)
**Примечание:** Godot не поддерживает использование кубических карт в [PanoramaSkyMaterial](type-PanoramaSkyMaterial.md). Чтобы использовать кубическую карту в качестве скайбокса, преобразуйте [PanoramaSkyMaterial](type-PanoramaSkyMaterial.md) по умолчанию в [ShaderMaterial](type-ShaderMaterial.md) с помощью раскрывающегося списка ресурсов **Преобразовать в ShaderMaterial**, затем замените его код следующим:


```
shader_type sky;

uniform samplerCube source_panorama : filter_linear, source_color, hint_default_black;
uniform float exposure : hint_range(0, 128) = 1.0;

void sky() {
	//При импорте кубической карты из другого движка вам может потребоваться перевернуть один из компонентов `EYEDIR` ниже.
	// заменив его на `-EYEDIR`.
	vec3 eyedir = vec3(EYEDIR.x, EYEDIR.y, EYEDIR.z);
	COLOR = texture(source_panorama, eyedir).rgb * exposure;
}
```


После замены кода шейдера и сохранения укажите импортированный ресурс Cubemap в разделе Shader Parameters ShaderMaterial в инспекторе.
В качестве альтернативы вы можете использовать [этот инструмент](https://danilw.github.io/GLSL-howto/cubemap_to_panorama_js/cubemap_to_panorama.html) для преобразования кубической карты в равнопрямоугольную карту неба и использовать [PanoramaSkyMaterial](type-PanoramaSkyMaterial.md) как обычно.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-a79ce462386256"></a>

### `create_placeholder() → Resource`

[image_texture.cpp, строка 556](../source/scene/1eee8cbb1d8927.html#f57)

Модификаторы `const`

Создает версию-заполнитель этого ресурса ([PlaceholderCubemap](type-PlaceholderCubemap.md)).

## Реализация в исходниках

- [scene/resources/image_texture.cpp](../source/scene/1eee8cbb1d8927.html)
- [scene/resources/image_texture.h](../source/scene/1f1adac90a9d00.html)
