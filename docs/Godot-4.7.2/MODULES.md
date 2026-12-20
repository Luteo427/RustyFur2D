# Модули сборки

Для каждого каталога указаны назначение, точное условие can_build и классы, для которых модуль поставляет XML. Итоговый состав исполняемого файла также зависит от параметров SCons, целевой платформы и зависимостей.

## astcenc

Сжимает текстуры в блоки ASTC. Формат импорта определяет размер блока и требования к графическому устройству.

```python
def can_build(env, platform):
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/astcenc/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/astcenc/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/astcenc/SCsub)

## basis_universal

Кодирует и транскодирует переносимые сжатые текстуры Basis Universal в подходящий формат устройства.

```python
def can_build(env, platform):
    if env.editor_build:
        env.module_add_dependencies('basis_universal', ['tinyexr'])
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/basis_universal/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/basis_universal/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/basis_universal/SCsub)

## bcdec

Декодирует блоки сжатых текстур семейства BC в значения пикселей.

```python
def can_build(env, platform):
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/bcdec/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/bcdec/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/bcdec/SCsub)

## betsy

Выполняет сжатие текстур в форматы BC с использованием вычислительных шейдеров.

```python
def can_build(env, platform):
    return env.editor_build or env['betsy_export_templates']
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/betsy/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/betsy/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/betsy/SCsub)

## bmp

Загружает растровые изображения BMP.

```python
def can_build(env, platform):
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/bmp/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/bmp/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/bmp/SCsub)

## camera

Получает кадры с физических камер через реализации для конкретных ОС. Полученные кадры доступны как CameraFeed.

```python
def can_build(env, platform):
    import sys
    if sys.platform.startswith('freebsd') or sys.platform.startswith('openbsd'):
        return False
    return platform == 'macos' or platform == 'windows' or platform == 'linuxbsd' or (platform == 'android') or (platform == 'ios') or (platform == 'visionos')
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/camera/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/camera/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/camera/SCsub)

## csg

Строит объёмную геометрию булевыми операциями над формами CSG. Порядок узлов влияет на результат вычитания и пересечения.

```python
def can_build(env, platform):
    return not env['disable_3d']
```

Классы модуля · [CSGBox3D](api/type-CSGBox3D.md), [CSGCombiner3D](api/type-CSGCombiner3D.md), [CSGCylinder3D](api/type-CSGCylinder3D.md), [CSGMesh3D](api/type-CSGMesh3D.md), [CSGPolygon3D](api/type-CSGPolygon3D.md), [CSGPrimitive3D](api/type-CSGPrimitive3D.md), [CSGShape3D](api/type-CSGShape3D.md), [CSGSphere3D](api/type-CSGSphere3D.md), [CSGTorus3D](api/type-CSGTorus3D.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/csg/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/csg/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/csg/SCsub)

## cvtt

Предоставляет кодек блочного сжатия текстур на основе Convection Texture Tools.

```python
def can_build(env, platform):
    return env.editor_build or env['cvtt_export_templates']
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/cvtt/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/cvtt/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/cvtt/SCsub)

## dds

Читает контейнеры DirectDraw Surface с текстурами, уровнями детализации и сжатыми блоками.

```python
def can_build(env, platform):
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/dds/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/dds/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/dds/SCsub)

## enet

Реализует транспорт ENet и подключение к высокоуровневому MultiplayerAPI. Каналы и режимы передачи выбирает вызывающая сторона.

```python
def can_build(env, platform):
    return True
```

Классы модуля · [ENetConnection](api/type-ENetConnection.md), [ENetMultiplayerPeer](api/type-ENetMultiplayerPeer.md), [ENetPacketPeer](api/type-ENetPacketPeer.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/enet/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/enet/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/enet/SCsub)

## etcpak

Сжимает изображения в блочные форматы ETC и BC для импорта текстур.

```python
def can_build(env, platform):
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/etcpak/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/etcpak/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/etcpak/SCsub)

## fbx

Читает FBX и преобразует данные сцены через инфраструктуру импорта glTF.

```python
def can_build(env, platform):
    env.module_add_dependencies('fbx', ['gltf'])
    return not env['disable_3d']
```

Классы модуля · [EditorSceneFormatImporterFBX2GLTF](api/type-EditorSceneFormatImporterFBX2GLTF.md), [EditorSceneFormatImporterUFBX](api/type-EditorSceneFormatImporterUFBX.md), [FBXDocument](api/type-FBXDocument.md), [FBXState](api/type-FBXState.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/fbx/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/fbx/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/fbx/SCsub)

## freetype

Предоставляет библиотеку FreeType для загрузки шрифтов и получения контуров и растров глифов.

```python
def can_build(env, platform):
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/freetype/config.py) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/freetype/SCsub)

## gdscript

Реализует язык GDScript от токенизатора до виртуальной машины. Включает интеграцию редактора, отладку и языковой сервер.

```python
def can_build(env, platform):
    env.module_add_dependencies('gdscript', ['jsonrpc', 'websocket'], True)
    return True
```

Классы модуля · [@GDScript](api/type-@GDScript.md), [GDScript](api/type-GDScript.md), [GDScriptLanguageProtocol](api/type-GDScriptLanguageProtocol.md), [GDScriptSyntaxHighlighter](api/type-GDScriptSyntaxHighlighter.md), [GDScriptTextDocument](api/type-GDScriptTextDocument.md), [GDScriptWorkspace](api/type-GDScriptWorkspace.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gdscript/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gdscript/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gdscript/SCsub)

## glslang

Компилирует GLSL в SPIR-V для программируемых графических конвейеров.

```python
def can_build(env, platform):
    return env['vulkan'] or env['d3d12'] or env['metal']
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/glslang/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/glslang/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/glslang/SCsub)

## gltf

Читает и записывает glTF. Переносит иерархию объектов, меши, материалы, скелеты и анимацию между документом и деревом сцены.

```python
def can_build(env, platform):
    env.module_add_dependencies('gltf', ['csg', 'gridmap'], True)
    return not env['disable_3d']
```

Классы модуля · [EditorSceneFormatImporterBlend](api/type-EditorSceneFormatImporterBlend.md), [EditorSceneFormatImporterGLTF](api/type-EditorSceneFormatImporterGLTF.md), [GLTFAccessor](api/type-GLTFAccessor.md), [GLTFAnimation](api/type-GLTFAnimation.md), [GLTFBufferView](api/type-GLTFBufferView.md), [GLTFCamera](api/type-GLTFCamera.md), [GLTFDocument](api/type-GLTFDocument.md), [GLTFDocumentExtension](api/type-GLTFDocumentExtension.md), [GLTFDocumentExtensionConvertImporterMesh](api/type-GLTFDocumentExtensionConvertImporterMesh.md), [GLTFLight](api/type-GLTFLight.md), [GLTFMesh](api/type-GLTFMesh.md), [GLTFNode](api/type-GLTFNode.md), [GLTFObjectModelProperty](api/type-GLTFObjectModelProperty.md), [GLTFPhysicsBody](api/type-GLTFPhysicsBody.md), [GLTFPhysicsShape](api/type-GLTFPhysicsShape.md), [GLTFSkeleton](api/type-GLTFSkeleton.md), [GLTFSkin](api/type-GLTFSkin.md), [GLTFSpecGloss](api/type-GLTFSpecGloss.md), [GLTFState](api/type-GLTFState.md), [GLTFTexture](api/type-GLTFTexture.md), [GLTFTextureSampler](api/type-GLTFTextureSampler.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/SCsub)

## godot_physics_2d

Реализует двумерный физический сервер Godot, включая формы, пространства, тела, области, запросы и решение контактов.

```python
def can_build(env, platform):
    return not env['disable_physics_2d']
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/godot_physics_2d/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/godot_physics_2d/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/godot_physics_2d/SCsub)

## godot_physics_3d

Реализует трёхмерную физику Godot со своими пространствами, формами, телами, ограничениями и обработкой столкновений.

```python
def can_build(env, platform):
    return not env['disable_physics_3d']
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/godot_physics_3d/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/godot_physics_3d/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/godot_physics_3d/SCsub)

## gridmap

Размещает элементы MeshLibrary в ячейках трёхмерной сетки с дискретной ориентацией.

```python
def can_build(env, platform):
    return not env['disable_3d']
```

Классы модуля · [GridMap](api/type-GridMap.md), [GridMapEditorPlugin](api/type-GridMapEditorPlugin.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gridmap/SCsub)

## hdr

Читает изображения Radiance HDR с динамическим диапазоном, превышающим диапазон обычной восьмибитной текстуры.

```python
def can_build(env, platform):
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/hdr/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/hdr/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/hdr/SCsub)

## interactive_music

Организует плейлисты, синхронные потоки и управляемые переходы между музыкальными фрагментами.

```python
def can_build(env, platform):
    return True
```

Классы модуля · [AudioStreamInteractive](api/type-AudioStreamInteractive.md), [AudioStreamPlaybackInteractive](api/type-AudioStreamPlaybackInteractive.md), [AudioStreamPlaybackPlaylist](api/type-AudioStreamPlaybackPlaylist.md), [AudioStreamPlaybackSynchronized](api/type-AudioStreamPlaybackSynchronized.md), [AudioStreamPlaylist](api/type-AudioStreamPlaylist.md), [AudioStreamSynchronized](api/type-AudioStreamSynchronized.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/interactive_music/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/interactive_music/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/interactive_music/SCsub)

## jolt_physics

Подключает Jolt как реализацию PhysicsServer3D. Узлы физики работают через интерфейс сервера.

```python
def can_build(env, platform):
    return not env['disable_physics_3d']
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/jolt_physics/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/jolt_physics/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/jolt_physics/SCsub)

## jpg

Декодирует и кодирует изображения JPEG.

```python
def can_build(env, platform):
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/jpg/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/jpg/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/jpg/SCsub)

## jsonrpc

Разбирает и формирует сообщения JSON-RPC, связывая запросы с вызываемыми методами.

```python
def can_build(env, platform):
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/jsonrpc/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/jsonrpc/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/jsonrpc/SCsub)

## ktx

Загружает текстуры из контейнера KTX.

```python
def can_build(env, platform):
    env.module_add_dependencies('ktx', ['basis_universal'])
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/ktx/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/ktx/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/ktx/SCsub)

## lightmapper_rd

Выполняет запекание освещения через RenderingDevice и записывает результат для использования сценой.

```python
def can_build(env, platform):
    return env.editor_build
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/lightmapper_rd/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/lightmapper_rd/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/lightmapper_rd/SCsub)

## mbedtls

Предоставляет криптографический бэкенд, операции с сертификатами, TLS и DTLS.

```python
def can_build(env, platform):
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/mbedtls/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/mbedtls/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/mbedtls/SCsub)

## meshoptimizer

Оптимизирует данные геометрии, включая порядок индексов и построение уровней детализации.

```python
def can_build(env, platform):
    return not env['disable_3d']
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/meshoptimizer/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/meshoptimizer/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/meshoptimizer/SCsub)

## mobile_vr

Реализует интерфейс стереоскопического вывода MobileVR.

```python
def can_build(env, platform):
    return not env['disable_xr']
```

Классы модуля · [MobileVRInterface](api/type-MobileVRInterface.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/mobile_vr/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/mobile_vr/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/mobile_vr/SCsub)

## mono

Подключает .NET и C# к объектам Godot. Содержит управляемый API, генерацию привязок и поддержку проектов редактором.

```python
def can_build(env, platform):
    if env.editor_build:
        env.module_add_dependencies('mono', ['regex'])
    return True
```

Классы модуля · [CSharpScript](api/type-CSharpScript.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/mono/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/mono/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/mono/SCsub)

## mp3

Декодирует поток MP3 для аудиопроигрывателя.

```python
def can_build(env, platform):
    return True
```

Классы модуля · [AudioStreamMP3](api/type-AudioStreamMP3.md), [ResourceImporterMP3](api/type-ResourceImporterMP3.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/mp3/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/mp3/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/mp3/SCsub)

## msdfgen

Генерирует многоканальные поля расстояния для масштабируемого отображения контуров шрифтов.

```python
def can_build(env, platform):
    env.module_add_dependencies('msdfgen', ['freetype'])
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/msdfgen/config.py) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/msdfgen/SCsub)

## multiplayer

Реализует SceneMultiplayer, RPC и репликацию узлов. Спавнер управляет созданием экземпляров, синхронизатор передаёт выбранные свойства.

```python
def can_build(env, platform):
    return True
```

Классы модуля · [MultiplayerSpawner](api/type-MultiplayerSpawner.md), [MultiplayerSynchronizer](api/type-MultiplayerSynchronizer.md), [OfflineMultiplayerPeer](api/type-OfflineMultiplayerPeer.md), [SceneMultiplayer](api/type-SceneMultiplayer.md), [SceneReplicationConfig](api/type-SceneReplicationConfig.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/multiplayer/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/multiplayer/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/multiplayer/SCsub)

## navigation_2d

Управляет двумерными картами навигации, регионами, поиском пути и избеганием препятствий.

```python
def can_build(env, platform):
    return not env['disable_navigation_2d']
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/navigation_2d/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/navigation_2d/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/navigation_2d/SCsub)

## navigation_3d

Управляет трёхмерными картами, регионами и маршрутами по навигационной сетке.

```python
def can_build(env, platform):
    if env['disable_navigation_3d']:
        return False
    env.module_add_dependencies('navigation', ['csg', 'gridmap'], True)
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/navigation_3d/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/navigation_3d/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/navigation_3d/SCsub)

## noise

Предоставляет процедурный шум и текстуры, значения которых вычисляются по координатам.

```python
def can_build(env, platform):
    return True
```

Классы модуля · [FastNoiseLite](api/type-FastNoiseLite.md), [Noise](api/type-Noise.md), [NoiseTexture2D](api/type-NoiseTexture2D.md), [NoiseTexture3D](api/type-NoiseTexture3D.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/noise/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/noise/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/noise/SCsub)

## objectdb_profiler

Собирает информацию о зарегистрированных объектах для профилирования их количества и типа.

```python
def can_build(env, platform):
    return env.debug_features
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/objectdb_profiler/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/objectdb_profiler/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/objectdb_profiler/SCsub)

## ogg

Обрабатывает контейнер Ogg и последовательности пакетов, из которых кодек восстанавливает поток.

```python
def can_build(env, platform):
    return True
```

Классы модуля · [OggPacketSequence](api/type-OggPacketSequence.md), [OggPacketSequencePlayback](api/type-OggPacketSequencePlayback.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/ogg/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/ogg/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/ogg/SCsub)

## openxr

Связывает Godot со средой выполнения OpenXR, включая действия, позы, трекеры и расширения интерфейса XR.

```python
def can_build(env, platform):
    if platform in ('linuxbsd', 'windows', 'android', 'macos'):
        return not env['disable_xr']
    else:
        return False
```

Классы модуля · [OpenXRAPIExtension](api/type-OpenXRAPIExtension.md), [OpenXRAction](api/type-OpenXRAction.md), [OpenXRActionBindingModifier](api/type-OpenXRActionBindingModifier.md), [OpenXRActionMap](api/type-OpenXRActionMap.md), [OpenXRActionSet](api/type-OpenXRActionSet.md), [OpenXRAnalogThresholdModifier](api/type-OpenXRAnalogThresholdModifier.md), [OpenXRAnchorTracker](api/type-OpenXRAnchorTracker.md), [OpenXRAndroidThreadSettingsExtension](api/type-OpenXRAndroidThreadSettingsExtension.md), [OpenXRBindingModifier](api/type-OpenXRBindingModifier.md), [OpenXRBindingModifierEditor](api/type-OpenXRBindingModifierEditor.md), [OpenXRCompositionLayer](api/type-OpenXRCompositionLayer.md), [OpenXRCompositionLayerCylinder](api/type-OpenXRCompositionLayerCylinder.md), [OpenXRCompositionLayerEquirect](api/type-OpenXRCompositionLayerEquirect.md), [OpenXRCompositionLayerQuad](api/type-OpenXRCompositionLayerQuad.md), [OpenXRDpadBindingModifier](api/type-OpenXRDpadBindingModifier.md), [OpenXRExtensionWrapper](api/type-OpenXRExtensionWrapper.md), [OpenXRExtensionWrapperExtension](api/type-OpenXRExtensionWrapperExtension.md), [OpenXRFrameSynthesisExtension](api/type-OpenXRFrameSynthesisExtension.md), [OpenXRFutureExtension](api/type-OpenXRFutureExtension.md), [OpenXRFutureResult](api/type-OpenXRFutureResult.md), [OpenXRHand](api/type-OpenXRHand.md), [OpenXRHapticBase](api/type-OpenXRHapticBase.md), [OpenXRHapticVibration](api/type-OpenXRHapticVibration.md), [OpenXRIPBinding](api/type-OpenXRIPBinding.md), [OpenXRIPBindingModifier](api/type-OpenXRIPBindingModifier.md), [OpenXRInteractionProfile](api/type-OpenXRInteractionProfile.md), [OpenXRInteractionProfileEditor](api/type-OpenXRInteractionProfileEditor.md), [OpenXRInteractionProfileEditorBase](api/type-OpenXRInteractionProfileEditorBase.md), [OpenXRInteractionProfileMetadata](api/type-OpenXRInteractionProfileMetadata.md), [OpenXRInterface](api/type-OpenXRInterface.md), [OpenXRMarkerTracker](api/type-OpenXRMarkerTracker.md), [OpenXRPlaneTracker](api/type-OpenXRPlaneTracker.md), [OpenXRRenderModel](api/type-OpenXRRenderModel.md), [OpenXRRenderModelExtension](api/type-OpenXRRenderModelExtension.md), [OpenXRRenderModelManager](api/type-OpenXRRenderModelManager.md), [OpenXRSpatialAnchorCapability](api/type-OpenXRSpatialAnchorCapability.md), [OpenXRSpatialCapabilityConfigurationAnchor](api/type-OpenXRSpatialCapabilityConfigurationAnchor.md), [OpenXRSpatialCapabilityConfigurationAprilTag](api/type-OpenXRSpatialCapabilityConfigurationAprilTag.md), [OpenXRSpatialCapabilityConfigurationAruco](api/type-OpenXRSpatialCapabilityConfigurationAruco.md), [OpenXRSpatialCapabilityConfigurationBaseHeader](api/type-OpenXRSpatialCapabilityConfigurationBaseHeader.md), [OpenXRSpatialCapabilityConfigurationMicroQrCode](api/type-OpenXRSpatialCapabilityConfigurationMicroQrCode.md), [OpenXRSpatialCapabilityConfigurationPlaneTracking](api/type-OpenXRSpatialCapabilityConfigurationPlaneTracking.md), [OpenXRSpatialCapabilityConfigurationQrCode](api/type-OpenXRSpatialCapabilityConfigurationQrCode.md), [OpenXRSpatialComponentAnchorList](api/type-OpenXRSpatialComponentAnchorList.md), [OpenXRSpatialComponentBounded2DList](api/type-OpenXRSpatialComponentBounded2DList.md), [OpenXRSpatialComponentBounded3DList](api/type-OpenXRSpatialComponentBounded3DList.md), [OpenXRSpatialComponentData](api/type-OpenXRSpatialComponentData.md), [OpenXRSpatialComponentMarkerList](api/type-OpenXRSpatialComponentMarkerList.md), [OpenXRSpatialComponentMesh2DList](api/type-OpenXRSpatialComponentMesh2DList.md), [OpenXRSpatialComponentMesh3DList](api/type-OpenXRSpatialComponentMesh3DList.md), [OpenXRSpatialComponentParentList](api/type-OpenXRSpatialComponentParentList.md), [OpenXRSpatialComponentPersistenceList](api/type-OpenXRSpatialComponentPersistenceList.md), [OpenXRSpatialComponentPlaneAlignmentList](api/type-OpenXRSpatialComponentPlaneAlignmentList.md), [OpenXRSpatialComponentPlaneSemanticLabelList](api/type-OpenXRSpatialComponentPlaneSemanticLabelList.md), [OpenXRSpatialComponentPolygon2DList](api/type-OpenXRSpatialComponentPolygon2DList.md), [OpenXRSpatialContextPersistenceConfig](api/type-OpenXRSpatialContextPersistenceConfig.md), [OpenXRSpatialEntityExtension](api/type-OpenXRSpatialEntityExtension.md), [OpenXRSpatialEntityTracker](api/type-OpenXRSpatialEntityTracker.md), [OpenXRSpatialMarkerTrackingCapability](api/type-OpenXRSpatialMarkerTrackingCapability.md), [OpenXRSpatialPlaneTrackingCapability](api/type-OpenXRSpatialPlaneTrackingCapability.md), [OpenXRSpatialQueryResultData](api/type-OpenXRSpatialQueryResultData.md), [OpenXRStructureBase](api/type-OpenXRStructureBase.md), [OpenXRVisibilityMask](api/type-OpenXRVisibilityMask.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/SCsub)

## raycast

Использует Embree для статических лучевых запросов, запекания освещения и отсечения невидимой геометрии.

```python
def can_build(env, platform):
    if env['arch'] == 'arm64' and platform == 'windows' and env.msvc:
        return False
    if env['arch'] in ['x86_64', 'arm64', 'wasm32']:
        return True
    if env['arch'] == 'x86_32' and platform == 'windows':
        return True
    return False
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/raycast/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/raycast/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/raycast/SCsub)

## regex

Компилирует регулярные выражения, выполняет поиск совпадений, извлекает группы и делает замены.

```python
def can_build(env, platform):
    return True
```

Классы модуля · [RegEx](api/type-RegEx.md), [RegExMatch](api/type-RegExMatch.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/regex/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/regex/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/regex/SCsub)

## svg

Растеризует изображения SVG для использования в текстурах и интерфейсе.

```python
def can_build(env, platform):
    env.module_add_dependencies('svg', ['jpg', 'webp'], True)
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/svg/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/svg/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/svg/SCsub)

## text_server_adv

Реализует сложную раскладку текста с формированием глифов и обработкой двунаправленного письма.

```python
def can_build(env, platform):
    env.module_add_dependencies('text_server_adv', ['freetype', 'msdfgen', 'svg'], True)
    return True
```

Классы модуля · [TextServerAdvanced](api/type-TextServerAdvanced.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/text_server_adv/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/text_server_adv/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/text_server_adv/SCsub)

## text_server_fb

Предоставляет упрощённую реализацию текстового сервера для сборок с ограниченным набором зависимостей.

```python
def can_build(env, platform):
    env.module_add_dependencies('text_server_fb', ['freetype', 'msdfgen', 'svg'], True)
    return True
```

Классы модуля · [TextServerFallback](api/type-TextServerFallback.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/text_server_fb/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/text_server_fb/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/text_server_fb/SCsub)

## tga

Декодирует растровые изображения Targa.

```python
def can_build(env, platform):
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/tga/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/tga/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/tga/SCsub)

## theora

Воспроизводит видеопотоки Theora.

```python
def can_build(env, platform):
    if env['arch'].startswith('rv'):
        return False
    env.module_add_dependencies('theora', ['ogg', 'vorbis'])
    return True
```

Классы модуля · [VideoStreamTheora](api/type-VideoStreamTheora.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/theora/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/theora/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/theora/SCsub)

## tinyexr

Читает и записывает изображения OpenEXR с расширенным динамическим диапазоном.

```python
def can_build(env, platform):
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/tinyexr/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/tinyexr/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/tinyexr/SCsub)

## upnp

Обнаруживает шлюзы UPnP и запрашивает сопоставления портов у поддерживающих эту операцию устройств.

```python
def can_build(env, platform):
    return True
```

Классы модуля · [UPNP](api/type-UPNP.md), [UPNPDevice](api/type-UPNPDevice.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/upnp/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/upnp/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/upnp/SCsub)

## vhacd

Разбивает невыпуклую геометрию на набор приближённых выпуклых оболочек для форм столкновения.

```python
def can_build(env, platform):
    return not env['disable_physics_3d']
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/vhacd/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/vhacd/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/vhacd/SCsub)

## visual_shader

Представляет шейдер как граф типизированных узлов. Связи между портами задают вычисления, из которых строится шейдерный код.

```python
def can_build(env, platform):
    return True
```

Классы модуля · [VisualShader](api/type-VisualShader.md), [VisualShaderNode](api/type-VisualShaderNode.md), [VisualShaderNodeBillboard](api/type-VisualShaderNodeBillboard.md), [VisualShaderNodeBooleanConstant](api/type-VisualShaderNodeBooleanConstant.md), [VisualShaderNodeBooleanParameter](api/type-VisualShaderNodeBooleanParameter.md), [VisualShaderNodeClamp](api/type-VisualShaderNodeClamp.md), [VisualShaderNodeColorConstant](api/type-VisualShaderNodeColorConstant.md), [VisualShaderNodeColorFunc](api/type-VisualShaderNodeColorFunc.md), [VisualShaderNodeColorOp](api/type-VisualShaderNodeColorOp.md), [VisualShaderNodeColorParameter](api/type-VisualShaderNodeColorParameter.md), [VisualShaderNodeComment](api/type-VisualShaderNodeComment.md), [VisualShaderNodeCompare](api/type-VisualShaderNodeCompare.md), [VisualShaderNodeConstant](api/type-VisualShaderNodeConstant.md), [VisualShaderNodeCubemap](api/type-VisualShaderNodeCubemap.md), [VisualShaderNodeCubemapParameter](api/type-VisualShaderNodeCubemapParameter.md), [VisualShaderNodeCurveTexture](api/type-VisualShaderNodeCurveTexture.md), [VisualShaderNodeCurveXYZTexture](api/type-VisualShaderNodeCurveXYZTexture.md), [VisualShaderNodeCustom](api/type-VisualShaderNodeCustom.md), [VisualShaderNodeDerivativeFunc](api/type-VisualShaderNodeDerivativeFunc.md), [VisualShaderNodeDeterminant](api/type-VisualShaderNodeDeterminant.md), [VisualShaderNodeDistanceFade](api/type-VisualShaderNodeDistanceFade.md), [VisualShaderNodeDotProduct](api/type-VisualShaderNodeDotProduct.md), [VisualShaderNodeExpression](api/type-VisualShaderNodeExpression.md), [VisualShaderNodeFaceForward](api/type-VisualShaderNodeFaceForward.md), [VisualShaderNodeFloatConstant](api/type-VisualShaderNodeFloatConstant.md), [VisualShaderNodeFloatFunc](api/type-VisualShaderNodeFloatFunc.md), [VisualShaderNodeFloatOp](api/type-VisualShaderNodeFloatOp.md), [VisualShaderNodeFloatParameter](api/type-VisualShaderNodeFloatParameter.md), [VisualShaderNodeFrame](api/type-VisualShaderNodeFrame.md), [VisualShaderNodeFresnel](api/type-VisualShaderNodeFresnel.md), [VisualShaderNodeGlobalExpression](api/type-VisualShaderNodeGlobalExpression.md), [VisualShaderNodeGroupBase](api/type-VisualShaderNodeGroupBase.md), [VisualShaderNodeIf](api/type-VisualShaderNodeIf.md), [VisualShaderNodeInput](api/type-VisualShaderNodeInput.md), [VisualShaderNodeIntConstant](api/type-VisualShaderNodeIntConstant.md), [VisualShaderNodeIntFunc](api/type-VisualShaderNodeIntFunc.md), [VisualShaderNodeIntOp](api/type-VisualShaderNodeIntOp.md), [VisualShaderNodeIntParameter](api/type-VisualShaderNodeIntParameter.md), [VisualShaderNodeIs](api/type-VisualShaderNodeIs.md), [VisualShaderNodeLinearSceneDepth](api/type-VisualShaderNodeLinearSceneDepth.md), [VisualShaderNodeMix](api/type-VisualShaderNodeMix.md), [VisualShaderNodeMultiplyAdd](api/type-VisualShaderNodeMultiplyAdd.md), [VisualShaderNodeOuterProduct](api/type-VisualShaderNodeOuterProduct.md), [VisualShaderNodeOutput](api/type-VisualShaderNodeOutput.md), [VisualShaderNodeParameter](api/type-VisualShaderNodeParameter.md), [VisualShaderNodeParameterRef](api/type-VisualShaderNodeParameterRef.md), [VisualShaderNodeParticleAccelerator](api/type-VisualShaderNodeParticleAccelerator.md), [VisualShaderNodeParticleBoxEmitter](api/type-VisualShaderNodeParticleBoxEmitter.md), [VisualShaderNodeParticleConeVelocity](api/type-VisualShaderNodeParticleConeVelocity.md), [VisualShaderNodeParticleEmit](api/type-VisualShaderNodeParticleEmit.md), [VisualShaderNodeParticleEmitter](api/type-VisualShaderNodeParticleEmitter.md), [VisualShaderNodeParticleMeshEmitter](api/type-VisualShaderNodeParticleMeshEmitter.md), [VisualShaderNodeParticleMultiplyByAxisAngle](api/type-VisualShaderNodeParticleMultiplyByAxisAngle.md), [VisualShaderNodeParticleOutput](api/type-VisualShaderNodeParticleOutput.md), [VisualShaderNodeParticleRandomness](api/type-VisualShaderNodeParticleRandomness.md), [VisualShaderNodeParticleRingEmitter](api/type-VisualShaderNodeParticleRingEmitter.md), [VisualShaderNodeParticleSphereEmitter](api/type-VisualShaderNodeParticleSphereEmitter.md), [VisualShaderNodeProximityFade](api/type-VisualShaderNodeProximityFade.md), [VisualShaderNodeRandomRange](api/type-VisualShaderNodeRandomRange.md), [VisualShaderNodeRemap](api/type-VisualShaderNodeRemap.md), [VisualShaderNodeReroute](api/type-VisualShaderNodeReroute.md), [VisualShaderNodeResizableBase](api/type-VisualShaderNodeResizableBase.md), [VisualShaderNodeRotationByAxis](api/type-VisualShaderNodeRotationByAxis.md), [VisualShaderNodeSDFRaymarch](api/type-VisualShaderNodeSDFRaymarch.md), [VisualShaderNodeSDFToScreenUV](api/type-VisualShaderNodeSDFToScreenUV.md), [VisualShaderNodeSample3D](api/type-VisualShaderNodeSample3D.md), [VisualShaderNodeScreenNormalWorldSpace](api/type-VisualShaderNodeScreenNormalWorldSpace.md), [VisualShaderNodeScreenUVToSDF](api/type-VisualShaderNodeScreenUVToSDF.md), [VisualShaderNodeSmoothStep](api/type-VisualShaderNodeSmoothStep.md), [VisualShaderNodeStep](api/type-VisualShaderNodeStep.md), [VisualShaderNodeSwitch](api/type-VisualShaderNodeSwitch.md), [VisualShaderNodeTexture](api/type-VisualShaderNodeTexture.md), [VisualShaderNodeTexture2DArray](api/type-VisualShaderNodeTexture2DArray.md), [VisualShaderNodeTexture2DArrayParameter](api/type-VisualShaderNodeTexture2DArrayParameter.md), [VisualShaderNodeTexture2DParameter](api/type-VisualShaderNodeTexture2DParameter.md), [VisualShaderNodeTexture3D](api/type-VisualShaderNodeTexture3D.md), [VisualShaderNodeTexture3DParameter](api/type-VisualShaderNodeTexture3DParameter.md), [VisualShaderNodeTextureParameter](api/type-VisualShaderNodeTextureParameter.md), [VisualShaderNodeTextureParameterTriplanar](api/type-VisualShaderNodeTextureParameterTriplanar.md), [VisualShaderNodeTextureSDF](api/type-VisualShaderNodeTextureSDF.md), [VisualShaderNodeTextureSDFNormal](api/type-VisualShaderNodeTextureSDFNormal.md), [VisualShaderNodeTransformCompose](api/type-VisualShaderNodeTransformCompose.md), [VisualShaderNodeTransformConstant](api/type-VisualShaderNodeTransformConstant.md), [VisualShaderNodeTransformDecompose](api/type-VisualShaderNodeTransformDecompose.md), [VisualShaderNodeTransformFunc](api/type-VisualShaderNodeTransformFunc.md), [VisualShaderNodeTransformOp](api/type-VisualShaderNodeTransformOp.md), [VisualShaderNodeTransformParameter](api/type-VisualShaderNodeTransformParameter.md), [VisualShaderNodeTransformVecMult](api/type-VisualShaderNodeTransformVecMult.md), [VisualShaderNodeUIntConstant](api/type-VisualShaderNodeUIntConstant.md), [VisualShaderNodeUIntFunc](api/type-VisualShaderNodeUIntFunc.md), [VisualShaderNodeUIntOp](api/type-VisualShaderNodeUIntOp.md), [VisualShaderNodeUIntParameter](api/type-VisualShaderNodeUIntParameter.md), [VisualShaderNodeUVFunc](api/type-VisualShaderNodeUVFunc.md), [VisualShaderNodeUVPolarCoord](api/type-VisualShaderNodeUVPolarCoord.md), [VisualShaderNodeVarying](api/type-VisualShaderNodeVarying.md), [VisualShaderNodeVaryingGetter](api/type-VisualShaderNodeVaryingGetter.md), [VisualShaderNodeVaryingSetter](api/type-VisualShaderNodeVaryingSetter.md), [VisualShaderNodeVec2Constant](api/type-VisualShaderNodeVec2Constant.md), [VisualShaderNodeVec2Parameter](api/type-VisualShaderNodeVec2Parameter.md), [VisualShaderNodeVec3Constant](api/type-VisualShaderNodeVec3Constant.md), [VisualShaderNodeVec3Parameter](api/type-VisualShaderNodeVec3Parameter.md), [VisualShaderNodeVec4Constant](api/type-VisualShaderNodeVec4Constant.md), [VisualShaderNodeVec4Parameter](api/type-VisualShaderNodeVec4Parameter.md), [VisualShaderNodeVectorBase](api/type-VisualShaderNodeVectorBase.md), [VisualShaderNodeVectorCompose](api/type-VisualShaderNodeVectorCompose.md), [VisualShaderNodeVectorDecompose](api/type-VisualShaderNodeVectorDecompose.md), [VisualShaderNodeVectorDistance](api/type-VisualShaderNodeVectorDistance.md), [VisualShaderNodeVectorFunc](api/type-VisualShaderNodeVectorFunc.md), [VisualShaderNodeVectorLen](api/type-VisualShaderNodeVectorLen.md), [VisualShaderNodeVectorOp](api/type-VisualShaderNodeVectorOp.md), [VisualShaderNodeVectorRefract](api/type-VisualShaderNodeVectorRefract.md), [VisualShaderNodeWorldPositionFromDepth](api/type-VisualShaderNodeWorldPositionFromDepth.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/SCsub)

## vorbis

Декодирует аудио Vorbis. Пакеты и контейнер обрабатываются совместно с модулем Ogg.

```python
def can_build(env, platform):
    env.module_add_dependencies('vorbis', ['ogg'])
    return True
```

Классы модуля · [AudioStreamOggVorbis](api/type-AudioStreamOggVorbis.md), [AudioStreamPlaybackOggVorbis](api/type-AudioStreamPlaybackOggVorbis.md), [ResourceImporterOggVorbis](api/type-ResourceImporterOggVorbis.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/vorbis/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/vorbis/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/vorbis/SCsub)

## webp

Читает и записывает изображения WebP.

```python
def can_build(env, platform):
    return True
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/webp/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/webp/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/webp/SCsub)

## webrtc

Предоставляет соединения WebRTC, каналы данных и адаптер многопользовательской связи. Реализация зависит от платформы.

```python
def can_build(env, platform):
    return True
```

Классы модуля · [WebRTCDataChannel](api/type-WebRTCDataChannel.md), [WebRTCDataChannelExtension](api/type-WebRTCDataChannelExtension.md), [WebRTCMultiplayerPeer](api/type-WebRTCMultiplayerPeer.md), [WebRTCPeerConnection](api/type-WebRTCPeerConnection.md), [WebRTCPeerConnectionExtension](api/type-WebRTCPeerConnectionExtension.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/webrtc/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/webrtc/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/webrtc/SCsub)

## websocket

Реализует обмен сообщениями WebSocket и транспорт для многопользовательского API.

```python
def can_build(env, platform):
    return True
```

Классы модуля · [WebSocketMultiplayerPeer](api/type-WebSocketMultiplayerPeer.md), [WebSocketPeer](api/type-WebSocketPeer.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/websocket/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/websocket/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/websocket/SCsub)

## webxr

Связывает XRInterface со средой WebXR браузера.

```python
def can_build(env, platform):
    if platform == 'web' and env['proxy_to_pthread']:
        return False
    return env['opengl3'] and (not env['disable_xr'])
```

Классы модуля · [WebXRInterface](api/type-WebXRInterface.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/webxr/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/webxr/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/webxr/SCsub)

## xatlas_unwrap

Генерирует развёртку UV для световых карт на основе геометрии меша.

```python
def can_build(env, platform):
    return env.editor_build
```

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/xatlas_unwrap/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/xatlas_unwrap/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/xatlas_unwrap/SCsub)

## zip

Предоставляет чтение и запись записей ZIP-архива через ZIPReader и ZIPPacker.

```python
def can_build(env, platform):
    return env['minizip']
```

Классы модуля · [ZIPPacker](api/type-ZIPPacker.md), [ZIPReader](api/type-ZIPReader.md)

[config.py](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/zip/config.py) · [register_types.cpp](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/zip/register_types.cpp) · [SCsub](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/zip/SCsub)
