# LightmapGI

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/LightmapGI.xml)

Вычисляет и сохраняет запеченные карты освещения для быстрого глобального освещения.

Узел [LightmapGI](type-LightmapGI.md) используется для вычисления и хранения запеченных карт освещения. Карты освещения используются для обеспечения высококачественного непрямого освещения с очень малой утечкой света. [LightmapGI](type-LightmapGI.md) также может обеспечивать грубые отражения с использованием сферических гармоник, если включен `directional`. Динамические объекты могут получать непрямое освещение благодаря *световым зондам*, которые можно автоматически размещать, устанавливая `generate_probes_subdiv` на значение, отличное от `GENERATE_PROBES_DISABLED`. Дополнительные зонды световых карт также можно добавлять, создавая узлы [LightmapProbe](type-LightmapProbe.md). Недостатком является то, что световые карты полностью статичны и не могут быть запечены в экспортированном проекте. Запекание узла [LightmapGI](type-LightmapGI.md) также медленнее по сравнению с [VoxelGI](type-VoxelGI.md).
**Процедурная генерация:** Функциональность запекания световых карт доступна только в редакторе. Это означает, что [LightmapGI](type-LightmapGI.md) не подходит для процедурно сгенерированных или созданных пользователем уровней. Для процедурно сгенерированных или созданных пользователем уровней используйте [VoxelGI](type-VoxelGI.md) или SDFGI (см. `Environment.sdfgi_enabled`).
**Производительность:** [LightmapGI](type-LightmapGI.md) обеспечивает наилучшую возможную производительность во время выполнения для глобального освещения. Подходит для аппаратного обеспечения низкого уровня, включая интегрированную графику и мобильные устройства.
**Примечание:** Из-за особенностей работы карт освещения большинство свойств имеют видимый эффект только после повторного запекания карт освещения.
**Примечание:** Запекание карт освещения на [CSGShape3D](type-CSGShape3D.md) и [PrimitiveMesh](type-PrimitiveMesh.md) не поддерживается, так как они не могут хранить данные UV2, необходимые для запекания.
**Примечание:** Если не установлены пользовательские карты освещения, [LightmapGI](type-LightmapGI.md) можно запекать только с устройств, поддерживающих рендереры Forward+ или Mobile.
**Примечание:** Узел [LightmapGI](type-LightmapGI.md) запекает только данные освещения для дочерних узлов своего родителя. Узлы, расположенные выше по иерархии сцены, не будут запекаться.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Lightmap global illumination](../manual/tutorials/3d/global_illumination/using_lightmap_gi.html)

## Свойства

<a id="entry-bf3ddc69057ab7"></a>

### `bias`

Тип `float` · Запись `set_bias` · Чтение `get_bias` · По умолчанию `0.0005`

Смещение, используемое при вычислении теней. Увеличение `bias` может исправить теневые угри на результирующей запеченной карте освещения, но может привести к появлению Peter-Panning (тени, не соединяющиеся с их источниками). На тени [Light3D](type-Light3D.md) в реальном времени это свойство `bias` не влияет.

<a id="entry-da938332b96d65"></a>

### `bounce_indirect_energy`

Тип `float` · Запись `set_bounce_indirect_energy` · Чтение `get_bounce_indirect_energy` · По умолчанию `1.0`

Множитель энергии для каждого отскока. Более высокие значения сделают непрямое освещение ярче. Значение `1.0` представляет физически точное поведение, но более высокие значения можно использовать, чтобы сделать непрямое освещение более заметным при использовании небольшого количества отскоков. Это можно использовать для ускорения времени запекания, уменьшив количество `bounces`, а затем увеличив `bounce_indirect_energy`.
**Примечание:** `bounce_indirect_energy` имеет эффект только в том случае, если для `bounces` задано значение большее или равное `1`.

<a id="entry-280a4c3a8c6967"></a>

### `bounces`

Тип `int` · Запись `set_bounces` · Чтение `get_bounces` · По умолчанию `3`

Количество отражений света, которые учитываются при запекании. Более высокие значения дают более яркое, реалистичное освещение за счет более длительного времени запекания. Если установлено значение `0`, запекается только окружающее освещение, прямой свет и испускаемое освещение.

<a id="entry-6334de21b8b230"></a>

### `camera_attributes`

Тип `CameraAttributes` · Запись `set_camera_attributes` · Чтение `get_camera_attributes`

Ресурс [CameraAttributes](type-CameraAttributes.md), который определяет уровни экспозиции для запекания. Свойства автоматической экспозиции и отсутствия экспозиции будут игнорироваться. Настройки экспозиции следует использовать для уменьшения динамического диапазона, присутствующего при запекании. Если экспозиция слишком высокая, [LightmapGI](type-LightmapGI.md) будет иметь артефакты полос или может иметь артефакты переэкспонирования.

<a id="entry-b46b652e184f0b"></a>

### `denoiser_range`

Тип `int` · Запись `set_denoiser_range` · Чтение `get_denoiser_range` · По умолчанию `10`

Расстояние в пикселях, с которого берется образец шумоподавителя. Более низкие значения сохраняют больше деталей, но могут давать неоднородные результаты, если качество карты освещения недостаточно высокое. Эффективно только если `use_denoiser` равно `true` и `ProjectSettings.rendering/lightmapping/denoising/denoiser` установлено в JNLM.

<a id="entry-fd9fd3901da0b1"></a>

### `denoiser_strength`

Тип `float` · Запись `set_denoiser_strength` · Чтение `get_denoiser_strength` · По умолчанию `0.1`

Сила шага шумоподавления, применяемого к сгенерированным картам освещения. Действует только если `use_denoiser` имеет значение `true` и `ProjectSettings.rendering/lightmapping/denoising/denoiser` имеет значение JNLM.

<a id="entry-7e4d1550577167"></a>

### `directional`

Тип `bool` · Запись `set_directional` · Чтение `is_directional` · По умолчанию `false`

Если `true`, запекает карты освещения, чтобы они содержали информацию о направлении в виде сферических гармоник. Это приводит к более реалистичному внешнему виду освещения, особенно с материалами с картами нормалей и для источников света, у которых запечен прямой свет (`Light3D.light_bake_mode` установлен на `Light3D.BAKE_STATIC` и с `Light3D.editor_only` установлен на `false`). Информация о направлении также используется для предоставления грубых отражений для статических и динамических объектов. Это имеет небольшие затраты производительности во время выполнения, так как шейдеру приходится выполнять больше работы для интерпретации информации о направлении из карты освещения. Направленные карты освещения также дольше запекаются и приводят к большему размеру файла.
**Примечание:** Имя свойства не имеет отношения к [DirectionalLight3D](type-DirectionalLight3D.md). `directional` работает со всеми типами освещения.

<a id="entry-9be162af1480b5"></a>

### `environment_custom_color`

Тип `Color` · Запись `set_environment_custom_color` · Чтение `get_environment_custom_color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет, используемый для освещения окружающей среды. Действует только если `environment_mode` — `ENVIRONMENT_MODE_CUSTOM_COLOR`.

<a id="entry-993698268d4d51"></a>

### `environment_custom_energy`

Тип `float` · Запись `set_environment_custom_energy` · Чтение `get_environment_custom_energy` · По умолчанию `1.0`

Множитель цвета для использования в освещении окружающей среды. Действует только если `environment_mode` имеет значение `ENVIRONMENT_MODE_CUSTOM_COLOR`.

<a id="entry-d69a389b0400fe"></a>

### `environment_custom_sky`

Тип `Sky` · Запись `set_environment_custom_sky` · Чтение `get_environment_custom_sky`

Небо, используемое как источник освещения среды. Действует только если `environment_mode` имеет значение `ENVIRONMENT_MODE_CUSTOM_SKY`.

<a id="entry-20419dc2364933"></a>

### `environment_mode`

Тип `int` · Запись `set_environment_mode` · Чтение `get_environment_mode` · Перечисление `LightmapGI.EnvironmentMode` · По умолчанию `1`

Режим среды, используемый при запекании карт освещения.

<a id="entry-65f50d822834a3"></a>

### `generate_probes_subdiv`

Тип `int` · Запись `set_generate_probes` · Чтение `get_generate_probes` · Перечисление `LightmapGI.GenerateProbes` · По умолчанию `2`

Уровень подразделения, используемый при автоматической генерации [LightmapProbe](type-LightmapProbe.md) для динамического освещения объектов. Более высокие значения приводят к более точному непрямому освещению динамических объектов за счет более длительного времени запекания и большего размера файла.
**Примечание:** Автоматически сгенерированные [LightmapProbe](type-LightmapProbe.md) не отображаются как узлы в доке дерева сцены и не могут быть изменены таким образом после генерации.
**Примечание:** Независимо от `generate_probes_subdiv`, прямое освещение динамических объектов всегда применяется с использованием узлов [Light3D](type-Light3D.md) в реальном времени.

<a id="entry-55740d8f02ccdc"></a>

### `interior`

Тип `bool` · Запись `set_interior` · Чтение `is_interior` · По умолчанию `false`

Если `true`, игнорировать окружающее освещение при запекании карт освещения.

<a id="entry-db9086974e4222"></a>

### `light_data`

Тип `LightmapGIData` · Запись `set_light_data` · Чтение `get_light_data`

[LightmapGIData](type-LightmapGIData.md), связанный с этим узлом [LightmapGI](type-LightmapGI.md). Этот ресурс автоматически создается после запекания и не предназначен для создания вручную.

<a id="entry-ce09a3ae6edf3a"></a>

### `max_texture_size`

Тип `int` · Запись `set_max_texture_size` · Чтение `get_max_texture_size` · По умолчанию `16384`

Максимальный размер текстуры для сгенерированного атласа текстур. Более высокие значения приведут к генерации меньшего количества срезов, но могут не работать на всех аппаратных средствах из-за аппаратных ограничений на размеры текстур. Оставьте `max_texture_size` в значении по умолчанию `16384`, если не уверены.

<a id="entry-3a8305ed57a623"></a>

### `quality`

Тип `int` · Запись `set_bake_quality` · Чтение `get_bake_quality` · Перечисление `LightmapGI.BakeQuality` · По умолчанию `1`

Предустановка качества для использования при запекании карт освещения. Это влияет на время запекания, но размеры выходных файлов остаются в основном одинаковыми на всех уровнях качества.
Чтобы еще больше ускорить время запекания, уменьшите `bounces`, отключите `use_denoiser` и/или уменьшите `texel_scale`.
Чтобы еще больше повысить качество, включите `supersampling` и/или увеличьте `texel_scale`.

<a id="entry-5a085fdc43c0ba"></a>

### `shadowmask_mode`

Тип `int` · Запись `set_shadowmask_mode` · Чтение `get_shadowmask_mode` · Перечисление `LightmapGIData.ShadowmaskMode` · По умолчанию `0`

Политика маскировки теней, используемая для направленных теней на статических объектах, запеченных с этим экземпляром [LightmapGI](type-LightmapGI.md).
Маскировка теней позволяет узлам [DirectionalLight3D](type-DirectionalLight3D.md) отбрасывать тени даже за пределами диапазона, определенного их свойством `DirectionalLight3D.directional_shadow_max_distance`. Это делается путем запекания текстуры, содержащей карту теней для направленного света, а затем использования этой текстуры в соответствии с текущим режимом маски теней.
**Примечание:** Текстура маски теней создается только в том случае, если `shadowmask_mode` не является `LightmapGIData.SHADOWMASK_MODE_NONE`. Чтобы увидеть разницу, вам нужно снова запечь карты освещения после переключения с `LightmapGIData.SHADOWMASK_MODE_NONE` на любой другой режим.

**experimental** 

<a id="entry-d6c072bba5dae7"></a>

### `supersampling`

Тип `bool` · Запись `set_supersampling_enabled` · Чтение `is_supersampling_enabled` · По умолчанию `false`

Если `true`, карты освещения запекаются с масштабом текселя, умноженным на `supersampling_factor`, и подвергаются пониженной выборке перед сохранением карты освещения (поэтому эффективная плотность текселя идентична отключенной суперсэмплировке).
Суперсэмплировка обеспечивает повышенное качество карты освещения с меньшим шумом, более плавными тенями и лучшим затенением мелкомасштабных особенностей объектов. Однако это может привести к значительному увеличению времени запекания и использования памяти при запекании карт освещения. Заполнение автоматически регулируется, чтобы избежать увеличения утечки света.

<a id="entry-9e6ac1946278ea"></a>

### `supersampling_factor`

Тип `float` · Запись `set_supersampling_factor` · Чтение `get_supersampling_factor` · По умолчанию `2.0`

Коэффициент, на который умножается плотность текселей )texel( для суперсэмплинга )supersampling(. Для достижения наилучших результатов используйте целочисленное значение. Хотя дробные значения допускаются, они могут привести к увеличению утечки света и размытости карты освещения.
Более высокие значения могут привести к лучшему качеству, но также увеличивают время запекания и использование памяти при запекании.
См. `supersampling` для получения дополнительной информации.

<a id="entry-0deaca9db52f2d"></a>

### `texel_scale`

Тип `float` · Запись `set_texel_scale` · Чтение `get_texel_scale` · По умолчанию `1.0`

Масштабирует плотность текселей карты освещения всех сеток для текущего запекания. Это множитель, который строится на существующем размере текселей карты освещения, определенном в каждой импортированной 3D-сцене, вместе с множителем плотности для каждой сетки (который предназначен для использования, когда одна и та же сетка используется в разных масштабах). Более низкие значения приведут к более быстрому времени запекания.
Например, удвоение `texel_scale` удваивает разрешение текстуры карты освещения для всех объектов *на каждой оси*, поэтому это *учетверит* количество текселей.

<a id="entry-61090e3299ea6c"></a>

### `use_denoiser`

Тип `bool` · Запись `set_use_denoiser` · Чтение `is_using_denoiser` · По умолчанию `true`

Если `true`, используется алгоритм шумоподавления на основе графического процессора на сгенерированной карте освещения. Это устраняет большую часть шума в сгенерированной карте освещения за счет более длительного времени запекания. Размеры файлов, как правило, не сильно зависят от использования шумоподавителя, хотя сжатие без потерь может лучше сжимать изображение с шумоподавлением.

<a id="entry-d91194cc1e0e9d"></a>

### `use_texture_for_bounces`

Тип `bool` · Запись `set_use_texture_for_bounces` · Чтение `is_using_texture_for_bounces` · По умолчанию `true`

Если `true`, текстура с информацией об освещении будет сгенерирована для ускорения генерации непрямого освещения за счет некоторой потери точности. Геометрия может демонстрировать дополнительные артефакты утечки света при использовании карт освещения с низким разрешением или UV, которые значительно растягивают карту освещения по поверхностям. Оставьте `use_texture_for_bounces` со значением по умолчанию `true`, если не уверены.
**Примечание:** `use_texture_for_bounces` имеет эффект только в том случае, если `bounces` установлен на значение большее или равное `1`.

## Константы и перечисления

<a id="entry-7ae80a0f525347"></a>

### `BAKE_QUALITY_LOW`

Значение `0` · Перечисление `BakeQuality`

Низкое качество запекания (самое быстрое время запекания). Качество этого пресета можно настроить, изменив `ProjectSettings.rendering/lightmapping/bake_quality/low_quality_ray_count` и `ProjectSettings.rendering/lightmapping/bake_quality/low_quality_probe_ray_count`.

<a id="entry-98b248affe444b"></a>

### `BAKE_QUALITY_MEDIUM`

Значение `1` · Перечисление `BakeQuality`

Среднее качество запекания (быстрое время запекания). Качество этого пресета можно настроить, изменив `ProjectSettings.rendering/lightmapping/bake_quality/medium_quality_ray_count` и `ProjectSettings.rendering/lightmapping/bake_quality/medium_quality_probe_ray_count`.

<a id="entry-d1f75d98ed4d9e"></a>

### `BAKE_QUALITY_HIGH`

Значение `2` · Перечисление `BakeQuality`

Высокое качество запекания (медленное время запекания). Качество этого пресета можно настроить, изменив `ProjectSettings.rendering/lightmapping/bake_quality/high_quality_ray_count` и `ProjectSettings.rendering/lightmapping/bake_quality/high_quality_probe_ray_count`.

<a id="entry-807e681d07e7ee"></a>

### `BAKE_QUALITY_ULTRA`

Значение `3` · Перечисление `BakeQuality`

Высочайшее качество запекания (самое медленное время запекания). Качество этого пресета можно настроить, изменив `ProjectSettings.rendering/lightmapping/bake_quality/ultra_quality_ray_count` и `ProjectSettings.rendering/lightmapping/bake_quality/ultra_quality_probe_ray_count`.

<a id="entry-56cc39f763a1f6"></a>

### `GENERATE_PROBES_DISABLED`

Значение `0` · Перечисление `GenerateProbes`

Не создавайте зонды карты освещения для освещения динамических объектов.

<a id="entry-6aa41e5ce8d112"></a>

### `GENERATE_PROBES_SUBDIV_4`

Значение `1` · Перечисление `GenerateProbes`

Самый низкий уровень подразделения (самое быстрое время запекания, наименьшие размеры файлов).

<a id="entry-814e9e8182eb06"></a>

### `GENERATE_PROBES_SUBDIV_8`

Значение `2` · Перечисление `GenerateProbes`

Низкий уровень подразделения (быстрое время запекания, небольшой размер файлов).

<a id="entry-66980331f36ee2"></a>

### `GENERATE_PROBES_SUBDIV_16`

Значение `3` · Перечисление `GenerateProbes`

Высокий уровень разбиения (медленное время запекания, большие размеры файлов).

<a id="entry-d142e6aceb4afd"></a>

### `GENERATE_PROBES_SUBDIV_32`

Значение `4` · Перечисление `GenerateProbes`

Самый высокий уровень подразделения (самое медленное время запекания, самые большие размеры файлов).

<a id="entry-dc2f9d0e9b5abc"></a>

### `BAKE_ERROR_OK`

Значение `0` · Перечисление `BakeError`

Запекание карты освещения прошло успешно.

<a id="entry-1e50725e03a3e1"></a>

### `BAKE_ERROR_NO_SCENE_ROOT`

Значение `1` · Перечисление `BakeError`

Запекание карты освещения не удалось, поскольку не удалось получить доступ к корневому узлу редактируемой сцены.

<a id="entry-c79367291fd479"></a>

### `BAKE_ERROR_FOREIGN_DATA`

Значение `2` · Перечисление `BakeError`

Запекание карты освещения не удалось, так как ресурс данных карты освещения встроен в сторонний ресурс.

<a id="entry-80cc98580b1a95"></a>

### `BAKE_ERROR_NO_LIGHTMAPPER`

Значение `3` · Перечисление `BakeError`

Запекание карты освещения не удалось, так как в этой сборке Godot отсутствует модуль карты освещения.

<a id="entry-b52bc7cb5cbb2d"></a>

### `BAKE_ERROR_NO_SAVE_PATH`

Значение `4` · Перечисление `BakeError`

Не удалось выполнить запекание карты освещения, так как путь сохранения [LightmapGIData](type-LightmapGIData.md) не настроен в ресурсе.

<a id="entry-767726633a0bd0"></a>

### `BAKE_ERROR_NO_MESHES`

Значение `5` · Перечисление `BakeError`

Запекание карты освещения не удалось, так как нет сеток, у которых `GeometryInstance3D.gi_mode` является `GeometryInstance3D.GI_MODE_STATIC` и с допустимым отображением UV2 в текущей сцене. Возможно, вам придется выбрать 3D-сцены в доке импорта и изменить их глобальный режим освещения соответствующим образом.

<a id="entry-7648def3c7c90c"></a>

### `BAKE_ERROR_MESHES_INVALID`

Значение `6` · Перечисление `BakeError`

Запекание карты освещения не удалось, так как средство создания карты освещения не смогло проанализировать некоторые сетки, отмеченные как статические для запекания.

<a id="entry-48e4e00d45b941"></a>

### `BAKE_ERROR_CANT_CREATE_IMAGE`

Значение `7` · Перечисление `BakeError`

Запекание карты освещения не удалось, поскольку полученное изображение не удалось сохранить или импортировать в Godot после сохранения.

<a id="entry-82a5d782f4e50c"></a>

### `BAKE_ERROR_USER_ABORTED`

Значение `8` · Перечисление `BakeError`

Пользователь прервал операцию запекания карты освещения (обычно нажав кнопку **Отмена** в диалоговом окне хода выполнения).

<a id="entry-da093e8367e9ef"></a>

### `BAKE_ERROR_TEXTURE_SIZE_TOO_SMALL`

Значение `9` · Перечисление `BakeError`

Запекание карты освещения не удалось, так как максимальный размер текстуры слишком мал для некоторых сеток, отмеченных для запекания.

<a id="entry-04c1698fa816ef"></a>

### `BAKE_ERROR_LIGHTMAP_TOO_SMALL`

Значение `10` · Перечисление `BakeError`

Запекание карты освещения не удалось, так как карта освещения слишком мала.

<a id="entry-e3e496dd8f9d71"></a>

### `BAKE_ERROR_ATLAS_TOO_SMALL`

Значение `11` · Перечисление `BakeError`

Запекание карты освещения не удалось, поскольку карта освещения не смогла поместиться в атлас.

<a id="entry-43cca4688c49fc"></a>

### `ENVIRONMENT_MODE_DISABLED`

Значение `0` · Перечисление `EnvironmentMode`

Игнорируйте окружающее освещение при запекании световых карт.

<a id="entry-df1244ae9cfd4d"></a>

### `ENVIRONMENT_MODE_SCENE`

Значение `1` · Перечисление `EnvironmentMode`

Используйте освещение среды сцены при запекании карт освещения.
**Примечание:** Если запекать карты освещения в сцене без узла [WorldEnvironment](type-WorldEnvironment.md), это будет действовать как `ENVIRONMENT_MODE_DISABLED`. Предварительный просмотр неба и солнца редактора *не* учитывается [LightmapGI](type-LightmapGI.md) при запекании карт освещения.

<a id="entry-b3c7cbecedd662"></a>

### `ENVIRONMENT_MODE_CUSTOM_SKY`

Значение `2` · Перечисление `EnvironmentMode`

Используйте `environment_custom_sky` в качестве источника освещения окружающей среды при запекании карт освещения.

<a id="entry-4e309cf461bb71"></a>

### `ENVIRONMENT_MODE_CUSTOM_COLOR`

Значение `3` · Перечисление `EnvironmentMode`

Используйте `environment_custom_color`, умноженный на `environment_custom_energy`, в качестве постоянного источника освещения окружающей среды при запекании карт освещения.

## Дополнительные методы в дампе Windows

<a id="entry-c8e060418f99b1"></a>

### `set_light_data(data: LightmapGIData) → void`

[lightmap_gi.cpp, строка 1789](../source/scene/86960d0b338b8b.html#f57)

Записывает значение свойства `light_data`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7ed51d8cb1fddc"></a>

### `get_light_data() → LightmapGIData`

[lightmap_gi.cpp, строка 1809](../source/scene/86960d0b338b8b.html#f58)

Возвращает значение свойства `light_data`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-24a634c19e2f8b"></a>

### `set_bake_quality(bake_quality: enum::LightmapGI.BakeQuality) → void`

[lightmap_gi.cpp, строка 1813](../source/scene/86960d0b338b8b.html#f59)

Записывает значение свойства `quality`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-70902afe2f64fc"></a>

### `get_bake_quality() → enum::LightmapGI.BakeQuality`

[lightmap_gi.cpp, строка 1817](../source/scene/86960d0b338b8b.html#f60)

Возвращает значение свойства `quality`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2eeedfe90a708c"></a>

### `set_bounces(bounces: int) → void`

[lightmap_gi.cpp, строка 1920](../source/scene/86960d0b338b8b.html#f84)

Записывает значение свойства `bounces`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b86b38628448ee"></a>

### `get_bounces() → int`

[lightmap_gi.cpp, строка 1925](../source/scene/86960d0b338b8b.html#f85)

Возвращает значение свойства `bounces`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-75c4158110b734"></a>

### `set_bounce_indirect_energy(bounce_indirect_energy: float) → void`

[lightmap_gi.cpp, строка 1929](../source/scene/86960d0b338b8b.html#f86)

Записывает значение свойства `bounce_indirect_energy`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-04dba52f1710e2"></a>

### `get_bounce_indirect_energy() → float`

[lightmap_gi.cpp, строка 1934](../source/scene/86960d0b338b8b.html#f87)

Возвращает значение свойства `bounce_indirect_energy`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b5e8c3b5f8d225"></a>

### `set_generate_probes(subdivision: enum::LightmapGI.GenerateProbes) → void`

[lightmap_gi.cpp, строка 1986](../source/scene/86960d0b338b8b.html#f98)

Записывает значение свойства `generate_probes_subdiv`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3da90a0bf78ce3"></a>

### `get_generate_probes() → enum::LightmapGI.GenerateProbes`

[lightmap_gi.cpp, строка 1990](../source/scene/86960d0b338b8b.html#f99)

Возвращает значение свойства `generate_probes_subdiv`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e8a03222aaedbb"></a>

### `set_bias(bias: float) → void`

[lightmap_gi.cpp, строка 1938](../source/scene/86960d0b338b8b.html#f88)

Записывает значение свойства `bias`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1efdbfa16428f4"></a>

### `get_bias() → float`

[lightmap_gi.cpp, строка 1943](../source/scene/86960d0b338b8b.html#f89)

Возвращает значение свойства `bias`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5f79e8f67fbaf3"></a>

### `set_environment_mode(mode: enum::LightmapGI.EnvironmentMode) → void`

[lightmap_gi.cpp, строка 1887](../source/scene/86960d0b338b8b.html#f76)

Записывает значение свойства `environment_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f812bb7b22e40"></a>

### `get_environment_mode() → enum::LightmapGI.EnvironmentMode`

[lightmap_gi.cpp, строка 1892](../source/scene/86960d0b338b8b.html#f77)

Возвращает значение свойства `environment_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ff1f8d75e03990"></a>

### `set_environment_custom_sky(sky: Sky) → void`

[lightmap_gi.cpp, строка 1896](../source/scene/86960d0b338b8b.html#f78)

Записывает значение свойства `environment_custom_sky`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-906d0dcec5b868"></a>

### `get_environment_custom_sky() → Sky`

[lightmap_gi.cpp, строка 1900](../source/scene/86960d0b338b8b.html#f79)

Возвращает значение свойства `environment_custom_sky`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-72a434810c1a32"></a>

### `set_environment_custom_color(color: Color) → void`

[lightmap_gi.cpp, строка 1904](../source/scene/86960d0b338b8b.html#f80)

Записывает значение свойства `environment_custom_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7a4d0e7429ac48"></a>

### `get_environment_custom_color() → Color`

[lightmap_gi.cpp, строка 1908](../source/scene/86960d0b338b8b.html#f81)

Возвращает значение свойства `environment_custom_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-05fc436efeb4c1"></a>

### `set_environment_custom_energy(energy: float) → void`

[lightmap_gi.cpp, строка 1912](../source/scene/86960d0b338b8b.html#f82)

Записывает значение свойства `environment_custom_energy`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47b2fe20fe126c"></a>

### `get_environment_custom_energy() → float`

[lightmap_gi.cpp, строка 1916](../source/scene/86960d0b338b8b.html#f83)

Возвращает значение свойства `environment_custom_energy`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fa78bac109c7a2"></a>

### `set_texel_scale(texel_scale: float) → void`

[lightmap_gi.cpp, строка 1947](../source/scene/86960d0b338b8b.html#f90)

Записывает значение свойства `texel_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ae87840c3d100d"></a>

### `get_texel_scale() → float`

[lightmap_gi.cpp, строка 1952](../source/scene/86960d0b338b8b.html#f91)

Возвращает значение свойства `texel_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d0bfd2d6b2d6c5"></a>

### `set_max_texture_size(max_texture_size: int) → void`

[lightmap_gi.cpp, строка 1956](../source/scene/86960d0b338b8b.html#f92)

Записывает значение свойства `max_texture_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-34aebf6a3410be"></a>

### `get_max_texture_size() → int`

[lightmap_gi.cpp, строка 1962](../source/scene/86960d0b338b8b.html#f93)

Возвращает значение свойства `max_texture_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-80197d7b8be2db"></a>

### `set_supersampling_enabled(enable: bool) → void`

[lightmap_gi.cpp, строка 1966](../source/scene/86960d0b338b8b.html#f94)

Записывает значение свойства `supersampling`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-887b41cef79c9d"></a>

### `is_supersampling_enabled() → bool`

[lightmap_gi.cpp, строка 1972](../source/scene/86960d0b338b8b.html#f95)

Возвращает значение свойства `supersampling`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e8d36e5e362e8f"></a>

### `set_supersampling_factor(factor: float) → void`

[lightmap_gi.cpp, строка 1976](../source/scene/86960d0b338b8b.html#f96)

Записывает значение свойства `supersampling_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d30806eff9058d"></a>

### `get_supersampling_factor() → float`

[lightmap_gi.cpp, строка 1982](../source/scene/86960d0b338b8b.html#f97)

Возвращает значение свойства `supersampling_factor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8ccb528a08ed0f"></a>

### `set_use_denoiser(use_denoiser: bool) → void`

[lightmap_gi.cpp, строка 1825](../source/scene/86960d0b338b8b.html#f62)

Записывает значение свойства `use_denoiser`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-20fa3ad8c36672"></a>

### `is_using_denoiser() → bool`

[lightmap_gi.cpp, строка 1830](../source/scene/86960d0b338b8b.html#f63)

Возвращает значение свойства `use_denoiser`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-573c65599edefc"></a>

### `set_denoiser_strength(denoiser_strength: float) → void`

[lightmap_gi.cpp, строка 1834](../source/scene/86960d0b338b8b.html#f64)

Записывает значение свойства `denoiser_strength`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0feb6d5fa9d154"></a>

### `get_denoiser_strength() → float`

[lightmap_gi.cpp, строка 1838](../source/scene/86960d0b338b8b.html#f65)

Возвращает значение свойства `denoiser_strength`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a7fe54cd691595"></a>

### `set_denoiser_range(denoiser_range: int) → void`

[lightmap_gi.cpp, строка 1842](../source/scene/86960d0b338b8b.html#f66)

Записывает значение свойства `denoiser_range`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7297b88178d20f"></a>

### `get_denoiser_range() → int`

[lightmap_gi.cpp, строка 1846](../source/scene/86960d0b338b8b.html#f67)

Возвращает значение свойства `denoiser_range`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1a4f8890ea53b3"></a>

### `set_interior(enable: bool) → void`

[lightmap_gi.cpp, строка 1879](../source/scene/86960d0b338b8b.html#f74)

Записывает значение свойства `interior`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-68bb0149cb39b0"></a>

### `is_interior() → bool`

[lightmap_gi.cpp, строка 1883](../source/scene/86960d0b338b8b.html#f75)

Возвращает значение свойства `interior`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-145ecbb96d9358"></a>

### `set_directional(directional: bool) → void`

[lightmap_gi.cpp, строка 1850](../source/scene/86960d0b338b8b.html#f68)

Записывает значение свойства `directional`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-af63de81c9bed6"></a>

### `is_directional() → bool`

[lightmap_gi.cpp, строка 1854](../source/scene/86960d0b338b8b.html#f69)

Возвращает значение свойства `directional`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e89d1c905f62bc"></a>

### `set_shadowmask_mode(mode: enum::LightmapGIData.ShadowmaskMode) → void`

[lightmap_gi.cpp, строка 1858](../source/scene/86960d0b338b8b.html#f70)

Записывает значение свойства `shadowmask_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-05d5a044149aa6"></a>

### `get_shadowmask_mode() → enum::LightmapGIData.ShadowmaskMode`

[lightmap_gi.cpp, строка 1867](../source/scene/86960d0b338b8b.html#f71)

Возвращает значение свойства `shadowmask_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-839736aea7f240"></a>

### `set_use_texture_for_bounces(use_texture_for_bounces: bool) → void`

[lightmap_gi.cpp, строка 1871](../source/scene/86960d0b338b8b.html#f72)

Записывает значение свойства `use_texture_for_bounces`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-107911678d2885"></a>

### `is_using_texture_for_bounces() → bool`

[lightmap_gi.cpp, строка 1875](../source/scene/86960d0b338b8b.html#f73)

Возвращает значение свойства `use_texture_for_bounces`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-616e003e2dc0d1"></a>

### `set_camera_attributes(camera_attributes: CameraAttributes) → void`

[lightmap_gi.cpp, строка 1994](../source/scene/86960d0b338b8b.html#f100)

Записывает значение свойства `camera_attributes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-afa2cdb1289023"></a>

### `get_camera_attributes() → CameraAttributes`

[lightmap_gi.cpp, строка 1998](../source/scene/86960d0b338b8b.html#f101)

Возвращает значение свойства `camera_attributes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/lightmap_gi.cpp](../source/scene/86960d0b338b8b.html)
