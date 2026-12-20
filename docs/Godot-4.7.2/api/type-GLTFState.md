# GLTFState

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFState.xml)

Представляет все данные файла glTF.

Содержит все узлы и ресурсы файла glTF. Используется [GLTFDocument](type-GLTFDocument.md) в качестве хранилища данных, что позволяет [GLTFDocument](type-GLTFDocument.md) и всем классам [GLTFDocumentExtension](type-GLTFDocumentExtension.md) оставаться без состояния.
GLTFState может быть заполнен путем чтения файла [GLTFDocument](type-GLTFDocument.md) или путем преобразования сцены Godot. Затем данные могут быть использованы для создания сцены Godot или сохранены в файле glTF. Код, который преобразуется в сцену Godot или из нее, может быть перехвачен в произвольных точках классами [GLTFDocumentExtension](type-GLTFDocumentExtension.md). Это позволяет сохранять пользовательские данные в файле glTF или преобразовывать пользовательские данные в узлы Godot или из них.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)
- [glTF asset header schema](https://github.com/KhronosGroup/glTF/blob/main/specification/2.0/schema/asset.schema.json)

## Методы

<a id="entry-e1375cd9f6a205"></a>

### `add_used_extension(extension_name: String, required: bool) → void`

[gltf_state.cpp, строка 158](../source/modules/e8c22f72ab8fbe.html#f1)

Добавляет расширение к списку расширений, используемых этим файлом glTF во время сериализации. Если `required` равен `true`, расширение также будет добавлено в список требуемых расширений. Не запускайте это в `GLTFDocumentExtension._export_post`, так как на этом этапе слишком поздно добавлять расширения. Окончательный список сортируется в алфавитном порядке.

<a id="entry-69afd0f734ef3d"></a>

### `append_data_to_buffers(data: PackedByteArray, deduplication: bool) → int`

[gltf_state.cpp, строка 456](../source/modules/e8c22f72ab8fbe.html#f70)

Добавляет заданный массив байтов `data` к буферам и создает для него [GLTFBufferView](type-GLTFBufferView.md). Возвращается индекс назначения [GLTFBufferView](type-GLTFBufferView.md). Если `deduplication` равен `true`, буферы сначала ищутся на наличие дубликатов данных, в противном случае всегда добавляются новые байты.

<a id="entry-d85e31093f3233"></a>

### `append_gltf_node(gltf_node: GLTFNode, godot_scene_node: Node, parent_node_index: int) → int`

[gltf_state.cpp, строка 482](../source/modules/e8c22f72ab8fbe.html#f71)

Добавляет заданный [GLTFNode](type-GLTFNode.md) к состоянию и возвращает его новый индекс. Это можно использовать для экспорта одного узла Godot как нескольких узлов glTF или для внедрения новых узлов glTF во время импорта. При импорте это должно быть вызвано до того, как `GLTFDocumentExtension._generate_scene_node` завершится для родительского узла. При экспорте это должно быть вызвано до того, как `GLTFDocumentExtension._export_node` запустится для родительского узла.
Параметр `godot_scene_node` — это узел сцены Godot, который соответствует этому узлу glTF. Настоятельно рекомендуется установить его на допустимый узел, но он может быть `null`, если нет соответствующего узла сцены Godot. Один узел сцены Godot может использоваться для нескольких узлов glTF, поэтому при экспорте нескольких узлов glTF для одного узла сцены Godot используйте один и тот же узел сцены Godot для каждого.
Параметр `parent_node_index` — это индекс родительского [GLTFNode](type-GLTFNode.md) в состоянии. Если `-1`, узел будет корневым, в противном случае новый узел будет добавлен в список дочерних узлов родителя. Индекс также будет записан в свойство `GLTFNode.parent` нового узла.

<a id="entry-387e99972ac01f"></a>

### `get_accessors() → GLTFAccessor[]`

[gltf_state.h, строка 229](../source/modules/1f1665a9121889.html#f12)

Модификаторы `const`

Возвращает список описателей доступа к типизированным данным glTF.

<a id="entry-42a7e1515caa1e"></a>

### `get_additional_data(extension_name: StringName) → Variant`

[gltf_state.cpp, строка 448](../source/modules/e8c22f72ab8fbe.html#f68)

Модификаторы `const`

Получает дополнительные произвольные данные в этом экземпляре [GLTFState](type-GLTFState.md). Это можно использовать для хранения данных о состоянии каждого файла в классах [GLTFDocumentExtension](type-GLTFDocumentExtension.md), что важно, поскольку они не имеют состояния.
Аргументом должно быть имя [GLTFDocumentExtension](type-GLTFDocumentExtension.md) (не обязательно совпадать с именем расширения в файле glTF), а возвращаемое значение может быть любым, которое вы задали. Если ничего не было задано, возвращаемое значение равно `null`.

<a id="entry-27d08987db3ea3"></a>

### `get_animation_player(anim_player_index: int) → AnimationPlayer`

[gltf_state.cpp, строка 397](../source/modules/e8c22f72ab8fbe.html#f57)

Модификаторы `const`

Возвращает узел [AnimationPlayer](type-AnimationPlayer.md) с указанным индексом. Эти узлы используются только в процессе экспорта при конвертации узлов Godot [AnimationPlayer](type-AnimationPlayer.md) в анимации glTF.

<a id="entry-c4bcc7db8f8b4c"></a>

### `get_animation_players_count(anim_player_index: int) → int`

[gltf_state.cpp, строка 393](../source/modules/e8c22f72ab8fbe.html#f56)

Модификаторы `const`

Возвращает количество узлов [AnimationPlayer](type-AnimationPlayer.md) в этом [GLTFState](type-GLTFState.md). Эти узлы используются только в процессе экспорта при преобразовании узлов Godot [AnimationPlayer](type-AnimationPlayer.md) в анимации glTF.

<a id="entry-9987746a4bcc48"></a>

### `get_animations() → GLTFAnimation[]`

[gltf_state.h, строка 313](../source/modules/1f1665a9121889.html#f36)

Модификаторы `const`

Возвращает массив всех [GLTFAnimation](type-GLTFAnimation.md) в файле glTF. При импорте они будут сгенерированы как анимации в узле [AnimationPlayer](type-AnimationPlayer.md). При экспорте они будут сгенерированы из узлов Godot [AnimationPlayer](type-AnimationPlayer.md).

<a id="entry-14403d2a31513e"></a>

### `get_buffer_views() → GLTFBufferView[]`

[gltf_state.h, строка 224](../source/modules/1f1665a9121889.html#f10)

Модификаторы `const`

Возвращает список представлений участков буферов glTF.

<a id="entry-27912bc29d3a1c"></a>

### `get_cameras() → GLTFCamera[]`

[gltf_state.h, строка 282](../source/modules/1f1665a9121889.html#f26)

Модификаторы `const`

Возвращает массив всех [GLTFCamera](type-GLTFCamera.md) в файле glTF. Это камеры, на которые ссылается индекс `GLTFNode.camera`.

<a id="entry-b0f39d7711a9e6"></a>

### `get_handle_binary_image() → int`

[gltf_state.h, строка 184](../source/modules/1f1665a9121889.html#f2)

Модификаторы `const`

Устаревший нетипизированный псевдоним для `handle_binary_image_mode`. При импорте файла glTF с неимпортированными необработанными бинарными изображениями, встроенными в бинарные буферы BLOB-объектов, в URI данных или в отдельные файлы, не импортированные Godot, этот параметр управляет обработкой изображений.

**deprecated** Вместо этого используйте `handle_binary_image_mode`.

<a id="entry-8482223f60b75c"></a>

### `get_images() → Texture2D[]`

[gltf_state.h, строка 272](../source/modules/1f1665a9121889.html#f22)

Модификаторы `const`

Получает изображения файла glTF как массив [Texture2D](type-Texture2D.md). Это изображения, на которые ссылается индекс `GLTFTexture.src_image`.

<a id="entry-b8ea29432579b9"></a>

### `get_lights() → GLTFLight[]`

[gltf_state.h, строка 287](../source/modules/1f1665a9121889.html#f28)

Модификаторы `const`

Возвращает массив всех [GLTFLight](type-GLTFLight.md) в файле glTF. Это источники света, на которые ссылается индекс `GLTFNode.light`.

<a id="entry-2928e641eefe06"></a>

### `get_materials() → Material[]`

[gltf_state.h, строка 239](../source/modules/1f1665a9121889.html#f16)

Модификаторы `const`

Возвращает список материалов документа glTF.

<a id="entry-2a4f055e16262d"></a>

### `get_meshes() → GLTFMesh[]`

[gltf_state.h, строка 234](../source/modules/1f1665a9121889.html#f14)

Модификаторы `const`

Возвращает массив всех [GLTFMesh](type-GLTFMesh.md)-ов в файле glTF. Это сетки, на которые ссылается индекс `GLTFNode.mesh`.

<a id="entry-e3b33112b5e7a1"></a>

### `get_node_index(scene_node: Node) → int`

[gltf_state.cpp, строка 384](../source/modules/e8c22f72ab8fbe.html#f55)

Модификаторы `const`

Возвращает индекс [GLTFNode](type-GLTFNode.md), соответствующий этому узлу сцены Godot. Это обратный метод `get_scene_node`. Полезно во время процесса экспорта.
**Примечание:** Не каждый узел сцены Godot будет иметь соответствующий [GLTFNode](type-GLTFNode.md), и не каждый [GLTFNode](type-GLTFNode.md) будет иметь сгенерированный узел сцены. Если для этого узла сцены нет индекса [GLTFNode](type-GLTFNode.md), возвращается `-1`.

<a id="entry-badd4e5ad0afb7"></a>

### `get_nodes() → GLTFNode[]`

[gltf_state.h, строка 214](../source/modules/1f1665a9121889.html#f6)

Модификаторы `const`

Возвращает массив всех [GLTFNode](type-GLTFNode.md) в файле glTF. Это узлы, на которые ссылаются `GLTFNode.children` и `root_nodes`. Сюда входят узлы, которые не могут быть сгенерированы в сцене Godot, или узлы, которые могут генерировать несколько узлов сцены Godot.

<a id="entry-d9cbaf6b3700ef"></a>

### `get_scene_node(gltf_node_index: int) → Node`

[gltf_state.cpp, строка 377](../source/modules/e8c22f72ab8fbe.html#f54)

Модификаторы `const`

Возвращает узел сцены Godot, который соответствует тому же индексу, что и [GLTFNode](type-GLTFNode.md), из которого он был сгенерирован. Это обратный метод `get_node_index`. Полезно во время процесса импорта.
**Примечание:** Не каждый [GLTFNode](type-GLTFNode.md) будет иметь сгенерированный узел сцены, и не каждый сгенерированный узел сцены будет иметь соответствующий [GLTFNode](type-GLTFNode.md). Если для этого индекса [GLTFNode](type-GLTFNode.md) нет узла сцены, возвращается `null`.

<a id="entry-0003349cda028e"></a>

### `get_skeletons() → GLTFSkeleton[]`

[gltf_state.h, строка 302](../source/modules/1f1665a9121889.html#f34)

Модификаторы `const`

Возвращает массив всех [GLTFSkeleton](type-GLTFSkeleton.md) в файле glTF. Это скелеты, на которые ссылается индекс `GLTFNode.skeleton`.

<a id="entry-303f5104e851ab"></a>

### `get_skins() → GLTFSkin[]`

[gltf_state.h, строка 277](../source/modules/1f1665a9121889.html#f24)

Модификаторы `const`

Возвращает массив всех [GLTFSkin](type-GLTFSkin.md) в файле glTF. Это скины, на которые ссылается индекс `GLTFNode.skin`.

<a id="entry-676a3fb214b220"></a>

### `get_texture_samplers() → GLTFTextureSampler[]`

[gltf_state.h, строка 267](../source/modules/1f1665a9121889.html#f20)

Модификаторы `const`

Извлекает массив сэмплеров текстур, которые используются текстурами, содержащимися в glTF.

<a id="entry-a392db23dbd382"></a>

### `get_textures() → GLTFTexture[]`

[gltf_state.h, строка 262](../source/modules/1f1665a9121889.html#f18)

Модификаторы `const`

Возвращает список текстур документа glTF.

<a id="entry-2fe25abf9fec9f"></a>

### `get_unique_animation_names() → String[]`

[gltf_state.h, строка 297](../source/modules/1f1665a9121889.html#f32)

Модификаторы `const`

Возвращает массив уникальных имен анимаций. Используется только в процессе импорта.

<a id="entry-fc83df0115de49"></a>

### `get_unique_names() → String[]`

[gltf_state.h, строка 292](../source/modules/1f1665a9121889.html#f30)

Модификаторы `const`

Возвращает массив уникальных имен узлов. Используется как в процессе импорта, так и в процессе экспорта.

<a id="entry-31edbf958c9735"></a>

### `set_accessors(accessors: GLTFAccessor[]) → void`

[gltf_state.h, строка 230](../source/modules/1f1665a9121889.html#f13)

Заменяет список описателей доступа к типизированным данным glTF переданным значением.

<a id="entry-200d0d9f98acfa"></a>

### `set_additional_data(extension_name: StringName, additional_data: Variant) → void`

[gltf_state.cpp, строка 452](../source/modules/e8c22f72ab8fbe.html#f69)

Устанавливает дополнительные произвольные данные в этом экземпляре [GLTFState](type-GLTFState.md). Это можно использовать для хранения данных о состоянии каждого файла в классах [GLTFDocumentExtension](type-GLTFDocumentExtension.md), что важно, поскольку они не имеют состояния.
Первым аргументом должно быть имя [GLTFDocumentExtension](type-GLTFDocumentExtension.md) (не обязательно совпадать с именем расширения в файле glTF), а вторым аргументом может быть все, что угодно.

<a id="entry-4caf551be8e364"></a>

### `set_animations(animations: GLTFAnimation[]) → void`

[gltf_state.h, строка 314](../source/modules/1f1665a9121889.html#f37)

Устанавливает [GLTFAnimation](type-GLTFAnimation.md)-ы в состояние. При импорте они будут сгенерированы как анимации в узле [AnimationPlayer](type-AnimationPlayer.md). При экспорте они будут сгенерированы из узлов Godot [AnimationPlayer](type-AnimationPlayer.md).

<a id="entry-1247088ca9192e"></a>

### `set_buffer_views(buffer_views: GLTFBufferView[]) → void`

[gltf_state.h, строка 225](../source/modules/1f1665a9121889.html#f11)

Заменяет список представлений участков буферов glTF переданным значением.

<a id="entry-2111dbf212e8da"></a>

### `set_cameras(cameras: GLTFCamera[]) → void`

[gltf_state.h, строка 283](../source/modules/1f1665a9121889.html#f27)

Устанавливает [GLTFCamera](type-GLTFCamera.md)-ы в состояние. Это камеры, на которые ссылается индекс `GLTFNode.camera`.

<a id="entry-10bea047f828c2"></a>

### `set_handle_binary_image(method: int) → void`

[gltf_state.h, строка 187](../source/modules/1f1665a9121889.html#f3)

Устаревший нетипизированный псевдоним для `handle_binary_image_mode`. При импорте файла glTF с неимпортированными необработанными бинарными изображениями, встроенными в бинарные буферы BLOB-объектов, в URI данных или в отдельные файлы, не импортированные Godot, этот параметр управляет обработкой изображений.

**deprecated** Вместо этого используйте `handle_binary_image_mode`.

<a id="entry-3b2c999fbb5539"></a>

### `set_images(images: Texture2D[]) → void`

[gltf_state.h, строка 273](../source/modules/1f1665a9121889.html#f23)

Устанавливает изображения в состояние, сохраненное как массив [Texture2D](type-Texture2D.md). Это может быть использовано во время экспорта. Это изображения, на которые ссылается индекс `GLTFTexture.src_image`.

<a id="entry-0d7893aadbf6a2"></a>

### `set_lights(lights: GLTFLight[]) → void`

[gltf_state.h, строка 288](../source/modules/1f1665a9121889.html#f29)

Устанавливает [GLTFLight](type-GLTFLight.md)-ы в состояние. Это источники света, на которые ссылается индекс `GLTFNode.light`.

<a id="entry-6aadfe4fc208a1"></a>

### `set_materials(materials: Material[]) → void`

[gltf_state.h, строка 240](../source/modules/1f1665a9121889.html#f17)

Заменяет список материалов документа glTF переданным значением.

<a id="entry-28d29133f6ba82"></a>

### `set_meshes(meshes: GLTFMesh[]) → void`

[gltf_state.h, строка 235](../source/modules/1f1665a9121889.html#f15)

Устанавливает [GLTFMesh](type-GLTFMesh.md)-ы в состоянии. Это сетки, на которые ссылается индекс `GLTFNode.mesh`.

<a id="entry-82967899432504"></a>

### `set_nodes(nodes: GLTFNode[]) → void`

[gltf_state.h, строка 215](../source/modules/1f1665a9121889.html#f7)

Устанавливает [GLTFNode](type-GLTFNode.md) в состояние. Это узлы, на которые ссылаются `GLTFNode.children` и `root_nodes`. Некоторые из установленных здесь узлов могут не генерироваться в сцене Godot или могут генерировать несколько узлов сцены Godot.

<a id="entry-d9bde4a925f9d7"></a>

### `set_skeletons(skeletons: GLTFSkeleton[]) → void`

[gltf_state.h, строка 303](../source/modules/1f1665a9121889.html#f35)

Устанавливает [GLTFSkeleton](type-GLTFSkeleton.md)-ы в состоянии. Это скелеты, на которые ссылается индекс `GLTFNode.skeleton`.

<a id="entry-bc8db5992989e2"></a>

### `set_skins(skins: GLTFSkin[]) → void`

[gltf_state.h, строка 278](../source/modules/1f1665a9121889.html#f25)

Устанавливает [GLTFSkin](type-GLTFSkin.md)-ы в состояние. Это скины, на которые ссылается индекс `GLTFNode.skin`.

<a id="entry-9901b4bccf8a90"></a>

### `set_texture_samplers(texture_samplers: GLTFTextureSampler[]) → void`

[gltf_state.h, строка 268](../source/modules/1f1665a9121889.html#f21)

Задает массив сэмплеров текстур, которые используются текстурами, содержащимися в glTF.

<a id="entry-30160c0848804b"></a>

### `set_textures(textures: GLTFTexture[]) → void`

[gltf_state.h, строка 263](../source/modules/1f1665a9121889.html#f19)

Заменяет список текстур документа glTF переданным значением.

<a id="entry-6109b4a5ca286d"></a>

### `set_unique_animation_names(unique_animation_names: String[]) → void`

[gltf_state.h, строка 298](../source/modules/1f1665a9121889.html#f33)

Устанавливает уникальные имена анимаций в состоянии. Используется только в процессе импорта.

<a id="entry-b593c671d6171e"></a>

### `set_unique_names(unique_names: String[]) → void`

[gltf_state.h, строка 293](../source/modules/1f1665a9121889.html#f31)

Устанавливает уникальные имена узлов в состоянии. Используется как в процессе импорта, так и в процессе экспорта.

## Свойства

<a id="entry-96d2792c4aef1a"></a>

### `bake_fps`

Тип `float` · Запись `set_bake_fps` · Чтение `get_bake_fps` · По умолчанию `30.0`

Частота кадров (FPS) анимации для импорта или экспорта.

<a id="entry-55ffbd06a2e383"></a>

### `base_path`

Тип `String` · Запись `set_base_path` · Чтение `get_base_path` · По умолчанию `""`

Путь к папке, связанной с этими данными glTF. Используется для поиска других файлов, на которые ссылается файл glTF, например, изображений или двоичных буферов. Будет установлен во время импорта при добавлении из файла и будет установлен во время экспорта при записи в файл.

<a id="entry-4cf98690e5d2b9"></a>

### `buffers`

Тип `PackedByteArray[]` · Запись `set_buffers` · Чтение `get_buffers` · По умолчанию `[]`

Массив двоичных буферов документа. Представления буферов выбирают из них диапазоны байтов.

<a id="entry-7497f837e90ac1"></a>

### `copyright`

Тип `String` · Запись `set_copyright` · Чтение `get_copyright` · По умолчанию `""`

Строка авторских прав в заголовке актива файла glTF. Устанавливается во время импорта, если присутствует, и экспорта, если не пусто. Для получения дополнительной информации см. документацию по заголовку актива glTF.

<a id="entry-0f7e08e3f2c3f6"></a>

### `create_animations`

Тип `bool` · Запись `set_create_animations` · Чтение `get_create_animations` · По умолчанию `true`

Определяет, создавать ли анимации при преобразовании документа в сцену.

<a id="entry-480c0ae67f9321"></a>

### `filename`

Тип `String` · Запись `set_filename` · Чтение `get_filename` · По умолчанию `""`

Имя файла, связанное с этими данными glTF. Если он заканчивается на `.gltf`, это текстовый glTF, в противном случае это двоичный GLB. Это будет установлено во время импорта при добавлении из файла и будет установлено во время экспорта при записи в файл. При записи в буфер это будет пустая строка.

<a id="entry-d3af44b4315520"></a>

### `glb_data`

Тип `PackedByteArray` · Запись `set_glb_data` · Чтение `get_glb_data` · По умолчанию `PackedByteArray()`

Двоичный буфер, прикрепленный к файлу .glb.

<a id="entry-1f0d26c262045e"></a>

### `handle_binary_image_mode`

Тип `int` · Запись `set_handle_binary_image_mode` · Чтение `get_handle_binary_image_mode` · Перечисление `GLTFState.HandleBinaryImageMode` · По умолчанию `1`

При импорте файла glTF с неимпортированными необработанными бинарными изображениями, встроенными в бинарные буферы BLOB-объектов, в URI данных или в отдельные файлы, не импортированные Godot, это свойство управляет обработкой изображений. Изображения могут быть отброшены, сохранены как отдельные файлы или встроены в сцену с потерями или без потерь. См. `HandleBinaryImageMode` для получения информации о параметрах.
Это свойство ничего не делает для файлов изображений в папке `res://`, импортированных Godot, поскольку они обрабатываются непосредственно импортером изображений Godot, и затем сцена Godot, сгенерированная из файла glTF, будет использовать изображения в том виде, в котором они были импортированы Godot.

<a id="entry-e564cfd88552b9"></a>

### `import_as_skeleton_bones`

Тип `bool` · Запись `set_import_as_skeleton_bones` · Чтение `get_import_as_skeleton_bones` · По умолчанию `false`

Если `true`, то все узлы GLTF в документе будут костями одного узла Godot [Skeleton 3D].

<a id="entry-c8340a9984b1af"></a>

### `json`

Тип `Dictionary` · Запись `set_json` · Чтение `get_json` · По умолчанию `{}`

Исходный необработанный документ JSON, соответствующий этому GLTFState.

<a id="entry-2828c54d6cca96"></a>

### `major_version`

Тип `int` · Запись `set_major_version` · Чтение `get_major_version` · По умолчанию `0`

Старшая часть номера версии формата glTF.

<a id="entry-68bfec6682374f"></a>

### `minor_version`

Тип `int` · Запись `set_minor_version` · Чтение `get_minor_version` · По умолчанию `0`

Младшая часть номера версии формата glTF.

<a id="entry-08aff908898e12"></a>

### `root_nodes`

Тип `PackedInt32Array` · Запись `set_root_nodes` · Чтение `get_root_nodes` · По умолчанию `PackedInt32Array()`

Корневые узлы файла glTF. Обычно файл glTF будет иметь только одну сцену и, следовательно, один корневой узел. Однако файл glTF может иметь несколько сцен и, следовательно, несколько корневых узлов, которые будут сгенерированы как родственные друг другу и как дочерние элементы корневого узла сгенерированной сцены Godot.

<a id="entry-64bbed6ef22ddb"></a>

### `scene_name`

Тип `String` · Запись `set_scene_name` · Чтение `get_scene_name` · По умолчанию `""`

Имя сцены. При импорте, если не указано, это будет имя файла. При экспорте, если указано, имя сцены будет сохранено в файле glTF.

<a id="entry-3da55e3378824d"></a>

### `use_named_skin_binds`

Тип `bool` · Запись `set_use_named_skin_binds` · Чтение `get_use_named_skin_binds` · По умолчанию `false`

Выбирает привязки Skin по имени кости при создании ресурсов из данных документа.

## Константы и перечисления

<a id="entry-4ff56fb01966e5"></a>

### `HANDLE_BINARY_IMAGE_MODE_DISCARD_TEXTURES`

Значение `0` · Перечисление `HandleBinaryImageMode`

При импорте файла glTF со встроенными бинарными изображениями все изображения отбрасываются, и вместо них используются нетекстурированные материалы. Изображения, хранящиеся в отдельных файлах в папке `res://`, не затрагиваются этим; они будут использоваться так, как были импортированы Godot.

<a id="entry-43a00102a7b28e"></a>

### `HANDLE_BINARY_IMAGE_MODE_EXTRACT_TEXTURES`

Значение `1` · Перечисление `HandleBinaryImageMode`

При импорте файла glTF со встроенными бинарными изображениями, программа извлекает их и сохраняет в отдельные файлы. Это позволяет импортировать изображение с помощью импортера изображений Godot, который затем может настраивать параметры импорта пользователем, включая, при необходимости, сжатие изображения в форматы текстур VRAM.
Это позволит сохранить байты изображения точно так, как они есть, без повторного сжатия. Для форматов изображений, предоставляемых расширениями glTF, имя файла будет заканчиваться расширением файла, предоставленным методом `GLTFDocumentExtension._get_image_file_extension` класса расширения.
**Примечание:** Эта опция доступна только в редакторе. Во время выполнения она работает так же, как `HANDLE_BINARY_IMAGE_MODE_EMBED_AS_UNCOMPRESSED`.

<a id="entry-66374f9e429f55"></a>

### `HANDLE_BINARY_IMAGE_MODE_EMBED_AS_BASISU`

Значение `2` · Перечисление `HandleBinaryImageMode`

При импорте файла glTF со встроенными бинарными изображениями в сгенерированную сцену встраиваются текстуры, сжатые с помощью Basis Universal в видеопамять. Изображения, хранящиеся в виде отдельных файлов в папке `res://`, не затрагиваются этим; они будут использоваться в том виде, в котором были импортированы Godot.

<a id="entry-225d455929d2ca"></a>

### `HANDLE_BINARY_IMAGE_MODE_EMBED_AS_UNCOMPRESSED`

Значение `3` · Перечисление `HandleBinaryImageMode`

При импорте файла glTF со встроенными бинарными изображениями, в сгенерированную сцену встраиваются текстуры, сжатые без потерь. Изображения, хранящиеся в отдельных файлах в папке `res://`, не затрагиваются этим; они будут использоваться так, как были импортированы Godot.

<a id="entry-66133be7742653"></a>

### `HANDLE_BINARY_DISCARD_TEXTURES`

Значение `0`

Отбрасывает все встроенные текстуры и использует нетекстурированные материалы.

**deprecated** Вместо этого используйте `HANDLE_BINARY_IMAGE_MODE_DISCARD_TEXTURES`.

<a id="entry-efcffa31ae1c3d"></a>

### `HANDLE_BINARY_EXTRACT_TEXTURES`

Значение `1`

Извлекает встроенные текстуры для повторного импорта и сжатия. Только редактор. Действует как несжатый во время выполнения.

**deprecated** Вместо этого используйте `HANDLE_BINARY_IMAGE_MODE_EXTRACT_TEXTURES`.

<a id="entry-d8f49d876b412e"></a>

### `HANDLE_BINARY_EMBED_AS_BASISU`

Значение `2`

Встраивает текстуры VRAM, сжатые с помощью Basis Universal, в сгенерированную сцену.

**deprecated** Используйте `HANDLE_BINARY_IMAGE_MODE_EMBED_AS_BASISU` вместо этого.

<a id="entry-96934c46359966"></a>

### `HANDLE_BINARY_EMBED_AS_UNCOMPRESSED`

Значение `3`

Встраивает текстуры, сжатые без потерь, в сгенерированную сцену, соответствуя старому поведению.

**deprecated** Вместо этого используйте `HANDLE_BINARY_IMAGE_MODE_EMBED_AS_UNCOMPRESSED`.

## Дополнительные методы в дампе Windows

<a id="entry-d8c8f39cc25ce5"></a>

### `get_json() → Dictionary`

[gltf_state.cpp, строка 169](../source/modules/e8c22f72ab8fbe.html#f2)

Возвращает значение свойства `json`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dbbb391f96bc5c"></a>

### `set_json(json: Dictionary) → void`

[gltf_state.cpp, строка 173](../source/modules/e8c22f72ab8fbe.html#f3)

Записывает значение свойства `json`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3516421f928c4"></a>

### `get_major_version() → int`

[gltf_state.cpp, строка 177](../source/modules/e8c22f72ab8fbe.html#f4)

Возвращает значение свойства `major_version`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2e5c7a239ae260"></a>

### `set_major_version(major_version: int) → void`

[gltf_state.cpp, строка 181](../source/modules/e8c22f72ab8fbe.html#f5)

Записывает значение свойства `major_version`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8373e8f2f9c595"></a>

### `get_minor_version() → int`

[gltf_state.cpp, строка 185](../source/modules/e8c22f72ab8fbe.html#f6)

Возвращает значение свойства `minor_version`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2cb30d6e565b47"></a>

### `set_minor_version(minor_version: int) → void`

[gltf_state.cpp, строка 189](../source/modules/e8c22f72ab8fbe.html#f7)

Записывает значение свойства `minor_version`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-da288ec1b38a47"></a>

### `get_copyright() → String`

[gltf_state.cpp, строка 193](../source/modules/e8c22f72ab8fbe.html#f8)

Возвращает значение свойства `copyright`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b305e1a381dade"></a>

### `set_copyright(copyright: String) → void`

[gltf_state.cpp, строка 197](../source/modules/e8c22f72ab8fbe.html#f9)

Записывает значение свойства `copyright`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6763a50166161c"></a>

### `get_glb_data() → PackedByteArray`

[gltf_state.cpp, строка 201](../source/modules/e8c22f72ab8fbe.html#f10)

Возвращает значение свойства `glb_data`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6c26ac49783cab"></a>

### `set_glb_data(glb_data: PackedByteArray) → void`

[gltf_state.cpp, строка 205](../source/modules/e8c22f72ab8fbe.html#f11)

Записывает значение свойства `glb_data`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dab3845be86c88"></a>

### `get_use_named_skin_binds() → bool`

[gltf_state.cpp, строка 209](../source/modules/e8c22f72ab8fbe.html#f12)

Возвращает значение свойства `use_named_skin_binds`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ae8916102080b1"></a>

### `set_use_named_skin_binds(use_named_skin_binds: bool) → void`

[gltf_state.cpp, строка 213](../source/modules/e8c22f72ab8fbe.html#f13)

Записывает значение свойства `use_named_skin_binds`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ccca24b455a0ae"></a>

### `get_buffers() → typedarray::PackedByteArray`

[gltf_state.h, строка 219](../source/modules/1f1665a9121889.html#f8)

Возвращает значение свойства `buffers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-846f3f70c49e4b"></a>

### `set_buffers(buffers: typedarray::PackedByteArray) → void`

[gltf_state.h, строка 220](../source/modules/1f1665a9121889.html#f9)

Записывает значение свойства `buffers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c036793ea117d7"></a>

### `get_scene_name() → String`

[gltf_state.cpp, строка 265](../source/modules/e8c22f72ab8fbe.html#f26)

Возвращает значение свойства `scene_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-57cdd3c714d4ae"></a>

### `set_scene_name(scene_name: String) → void`

[gltf_state.cpp, строка 269](../source/modules/e8c22f72ab8fbe.html#f27)

Записывает значение свойства `scene_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5c28fd1ea310e0"></a>

### `get_base_path() → String`

[gltf_state.cpp, строка 410](../source/modules/e8c22f72ab8fbe.html#f60)

Возвращает значение свойства `base_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ce9f97e05af3ca"></a>

### `set_base_path(base_path: String) → void`

[gltf_state.cpp, строка 414](../source/modules/e8c22f72ab8fbe.html#f61)

Записывает значение свойства `base_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8bca6d2add79bc"></a>

### `get_filename() → String`

[gltf_state.cpp, строка 437](../source/modules/e8c22f72ab8fbe.html#f66)

Возвращает значение свойства `filename`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8b75b54203e5e6"></a>

### `set_filename(filename: String) → void`

[gltf_state.cpp, строка 441](../source/modules/e8c22f72ab8fbe.html#f67)

Записывает значение свойства `filename`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8006066a99d450"></a>

### `get_root_nodes() → PackedInt32Array`

[gltf_state.cpp, строка 273](../source/modules/e8c22f72ab8fbe.html#f28)

Возвращает значение свойства `root_nodes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-810321eec4b059"></a>

### `set_root_nodes(root_nodes: PackedInt32Array) → void`

[gltf_state.cpp, строка 277](../source/modules/e8c22f72ab8fbe.html#f29)

Записывает значение свойства `root_nodes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ad3a6c59de80ea"></a>

### `get_create_animations() → bool`

[gltf_state.cpp, строка 353](../source/modules/e8c22f72ab8fbe.html#f48)

Возвращает значение свойства `create_animations`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a0c995850ed13f"></a>

### `set_create_animations(create_animations: bool) → void`

[gltf_state.cpp, строка 357](../source/modules/e8c22f72ab8fbe.html#f49)

Записывает значение свойства `create_animations`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2bf2b44ff800ea"></a>

### `get_import_as_skeleton_bones() → bool`

[gltf_state.cpp, строка 361](../source/modules/e8c22f72ab8fbe.html#f50)

Возвращает значение свойства `import_as_skeleton_bones`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-51f31dbaa7959b"></a>

### `set_import_as_skeleton_bones(import_as_skeleton_bones: bool) → void`

[gltf_state.cpp, строка 365](../source/modules/e8c22f72ab8fbe.html#f51)

Записывает значение свойства `import_as_skeleton_bones`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9ef38716b32f90"></a>

### `get_handle_binary_image_mode() → enum::GLTFState.HandleBinaryImageMode`

[gltf_state.h, строка 190](../source/modules/1f1665a9121889.html#f4)

Возвращает значение свойства `handle_binary_image_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8d32a152293cda"></a>

### `set_handle_binary_image_mode(method: enum::GLTFState.HandleBinaryImageMode) → void`

[gltf_state.h, строка 191](../source/modules/1f1665a9121889.html#f5)

Записывает значение свойства `handle_binary_image_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-42b6f449165ee3"></a>

### `set_bake_fps(value: float) → void`

[gltf_state.h, строка 169](../source/modules/1f1665a9121889.html#f1)

Записывает значение свойства `bake_fps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d507fa2fb401bc"></a>

### `get_bake_fps() → float`

[gltf_state.h, строка 165](../source/modules/1f1665a9121889.html#f0)

Возвращает значение свойства `bake_fps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/gltf/gltf_state.compat.inc](../source/modules/04ee11a9379d6c.html)
- [modules/gltf/gltf_state.cpp](../source/modules/e8c22f72ab8fbe.html)
- [modules/gltf/gltf_state.h](../source/modules/1f1665a9121889.html)
