# Три эксперимента на Godot 4.7.2

Примеры выполнены официальным Windows-редактором 4.7.2.stable.official.ed1daf0bf в режиме headless. Каждый блок представляет отдельный скрипт, наследующий SceneTree. Для повторения сохраните блок в пустом тестовом проекте и передайте его имя аргументу `godot --headless --path <проект> --script <скрипт>`. В последнем примере используется временный файл в user:// тестового проекта.

## Вход в дерево, упаковка и освобождение

Сначала собираем ветвь из двух узлов вне дерева. Добавление родителя к root активирует обе ноды. Затем дважды упаковываем одну и ту же ветвь. Единственное изменение между упаковками — присвоение owner дочернему узлу. В конце ставим родителя в очередь удаления и проверяем его валидность сразу и через два сигнала process_frame.

```gdscript
extends SceneTree

var trace: Array[String] = []

class TraceNode extends Node:
    var trace: Array[String]
    func _enter_tree() -> void:
        trace.append("enter " + str(name))
    func _ready() -> void:
        trace.append("ready " + str(name))
    func _exit_tree() -> void:
        trace.append("exit " + str(name))

func _initialize() -> void:
    run.call_deferred()

func run() -> void:
    var parent := TraceNode.new()
    parent.name = "Parent"
    parent.trace = trace
    var child := TraceNode.new()
    child.name = "Child"
    child.trace = trace
    parent.add_child(child)
    root.add_child(parent)
    print("enter_ready=", trace)
    var scene := PackedScene.new()
    var result := scene.pack(parent)
    assert(result == OK)
    print("packed_without_owner=", scene.get_state().get_node_count())
    child.owner = parent
    result = scene.pack(parent)
    assert(result == OK)
    print("packed_with_owner=", scene.get_state().get_node_count())
    parent.queue_free()
    print("queued=", parent.is_queued_for_deletion(), " valid=", is_instance_valid(parent))
    await process_frame
    await process_frame
    print("valid_after_frames=", is_instance_valid(parent))
    print("lifecycle=", trace)
    quit()
```

```text
enter_ready=["enter Parent", "enter Child", "ready Child", "ready Parent"]
packed_without_owner=1
packed_with_owner=2
queued=true valid=true
valid_after_frames=false
lifecycle=["enter Parent", "enter Child", "ready Child", "ready Parent", "exit Child", "exit Parent"]
```

Дочерний узел уже успел получить ready в обоих вариантах упаковки. В первой сцене сохранён только родитель, во второй сохранены оба узла. После queue_free объект ещё валиден в текущей точке исполнения. При выходе первым получил уведомление ребёнок. [Node](api/type-Node.md) · [PackedScene](api/type-PackedScene.md)

## Скорость персонажа и факт столкновения

У квадрата шириной 2 единицы начальная координата центра 0. Стена той же ширины стоит центром на 12. При 60 физических тиках в секунду и скорости 120 расчётное продвижение за тик равно 2. Вызов move_and_slide получает velocity через свойство узла. В этой конфигурации контакт возникает, когда правая грань персонажа достигает левой грани стены.

```gdscript
extends SceneTree

var ticks := 0
var actor := CharacterBody2D.new()

func shape(size: Vector2) -> CollisionShape2D:
    var resource := RectangleShape2D.new()
    resource.size = size
    var child := CollisionShape2D.new()
    child.shape = resource
    return child

func _initialize() -> void:
    Engine.physics_ticks_per_second = 60
    var wall := StaticBody2D.new()
    wall.position = Vector2(12, 0)
    wall.add_child(shape(Vector2(2, 30)))
    root.add_child(wall)
    actor.motion_mode = CharacterBody2D.MOTION_MODE_FLOATING
    actor.add_child(shape(Vector2(2, 2)))
    root.add_child(actor)
    actor.velocity = Vector2(120, 0)
    physics_frame.connect(step)

func step() -> void:
    ticks += 1
    var before := actor.position.x
    var hit := actor.move_and_slide()
    print("tick=", ticks, " dx=", snappedf(actor.position.x - before, 0.001),
        " x=", snappedf(actor.position.x, 0.001), " vx=", actor.velocity.x,
        " hit=", hit, " contacts=", actor.get_slide_collision_count())
    if hit or ticks == 10:
        quit()
```

```text
tick=1 dx=2.0 x=2.0 vx=120.0 hit=false contacts=0
tick=2 dx=2.0 x=4.0 vx=120.0 hit=false contacts=0
tick=3 dx=2.0 x=6.0 vx=120.0 hit=false contacts=0
tick=4 dx=2.0 x=8.0 vx=120.0 hit=false contacts=0
tick=5 dx=2.0 x=10.0 vx=120.0 hit=true contacts=1
```

На пятом тике метод сообщил о столкновении и зарегистрировал один контакт. Значение velocity.x в этой точке осталось 120. Для ответа на разные вопросы здесь читаются три разных результата — смещение позиции, возвращаемый bool и список столкновений. [CharacterBody2D](api/type-CharacterBody2D.md)

## Кэш ресурсов и независимая копия

Сохраняем Gradient в тестовый каталог, загружаем его дважды с обычным режимом кэширования и дублируем первый загруженный объект. Затем меняем цвет только через первую ссылку.

```gdscript
extends SceneTree

func _initialize() -> void:
    var gradient := Gradient.new()
    var path := "user://reference_gradient.tres"
    var saved := ResourceSaver.save(gradient, path)
    assert(saved == OK)
    var a := ResourceLoader.load(path) as Gradient
    var b := ResourceLoader.load(path) as Gradient
    var copy := a.duplicate() as Gradient
    a.set_color(0, Color.RED)
    print("shared=", a == b, " duplicate=", a == copy)
    print("cached_red=", b.get_color(0) == Color.RED,
        " duplicate_red=", copy.get_color(0) == Color.RED)
    DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
    quit()
```

```text
shared=true duplicate=false
cached_red=true duplicate_red=false
```

Две загрузки пути вернули один объект. Через вторую ссылку виден изменившийся цвет. У дубликата в этом примере независимая таблица цветов. Для ресурса со вложенными ресурсами поведение копирования нужно отдельно проверять с учётом параметров duplicate. [ResourceLoader](api/type-ResourceLoader.md) · [Resource](api/type-Resource.md)
