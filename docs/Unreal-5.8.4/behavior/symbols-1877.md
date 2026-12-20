# Записи 1876001–1877000

[По модулям](README.md) · [Предыдущий том](symbols-1876.md) · [Следующий том](symbols-1878.md)

<a id="sym-1876001"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ReduceFilterOp::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 778 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ReduceFilterOp::join(const ReduceFilterOp & other)
```

AST · строки 778–781

```
780 Вызывает mOp->join(*(other.mOp))
```

<a id="sym-1876002"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ReduceFilterOp::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 783 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::ReduceFilterOp::valid(size_t idx) const
```

Возвращает результат индексирования mValid значением idx. Проверка допустимости индекса внутри оператора [] зависит от типа mValid.

AST · строки 783–786

```
785 Возвращает mValid[idx]
```

<a id="sym-1876003"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ReduceFilterOp::op

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 788 · function

```
OpT & openvdb::OPENVDB_VERSION_NAME::tree::ReduceFilterOp::op()
```

Границы Ctags · строки 788–788

```
788 Возвращает *mOp
```

<a id="sym-1876004"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::DynamicNodeManagerLink

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 809 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::DynamicNodeManagerLink()
```

Явное объявление · строки 809–809

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1876005"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 812 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::foreachTopDown(const NodeOpT & op,RootT & root,bool threaded,size_t leafGrainSize,size_t nonLeafGrainSize)
```

AST · строки 812–820

```
815 Если (!op(root, /*index=*/0))
815   Завершает вызов без значения
816 Если (!mList.initRootChildren(root))
816   Завершает вызов без значения
817 Объявляет — ForeachFilterOp<NodeOpT> filterOp(op, mList.nodeCount());
818 Вызывает mList.foreachWithIndex(filterOp, threaded, LEVEL == 0 ? leafGrainSize : nonLeafGrainSize)
819 Вызывает mNext.foreachTopDownRecurse(filterOp, mList, threaded, leafGrainSize, nonLeafGrainSize)
```

<a id="sym-1876006"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::foreachTopDownRecurse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 823 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::foreachTopDownRecurse(const FilterOpT & filterOp,ParentT & parent,bool threaded,size_t leafGrainSize,size_t nonLeafGrainSize)
```

AST · строки 823–830

```
826 Если (!mList.initNodeChildren(parent, filterOp, !threaded))
826   Завершает вызов без значения
827 Объявляет — FilterOpT childFilterOp(filterOp.op(), mList.nodeCount());
828 Вызывает mList.foreachWithIndex(childFilterOp, threaded, LEVEL == 0 ? leafGrainSize : nonLeafGrainSize)
829 Вызывает mNext.foreachTopDownRecurse(childFilterOp, mList, threaded, leafGrainSize, nonLeafGrainSize)
```

<a id="sym-1876007"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 833 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::reduceTopDown(NodeOpT & op,RootT & root,bool threaded,size_t leafGrainSize,size_t nonLeafGrainSize)
```

AST · строки 833–841

```
836 Если (!op(root, /*index=*/0))
836   Завершает вызов без значения
837 Если (!mList.initRootChildren(root))
837   Завершает вызов без значения
838 Объявляет — ReduceFilterOp<NodeOpT> filterOp(op, mList.nodeCount());
839 Вызывает mList.reduceWithIndex(filterOp, threaded, LEVEL == 0 ? leafGrainSize : nonLeafGrainSize)
840 Вызывает mNext.reduceTopDownRecurse(filterOp, mList, threaded, leafGrainSize, nonLeafGrainSize)
```

<a id="sym-1876008"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::reduceTopDownRecurse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 844 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::reduceTopDownRecurse(FilterOpT & filterOp,ParentT & parent,bool threaded,size_t leafGrainSize,size_t nonLeafGrainSize)
```

AST · строки 844–851

```
847 Если (!mList.initNodeChildren(parent, filterOp, !threaded))
847   Завершает вызов без значения
848 Объявляет — FilterOpT childFilterOp(filterOp.op(), mList.nodeCount());
849 Вызывает mList.reduceWithIndex(childFilterOp, threaded, LEVEL == 0 ? leafGrainSize : nonLeafGrainSize)
850 Вызывает mNext.reduceTopDownRecurse(childFilterOp, mList, threaded, leafGrainSize, nonLeafGrainSize)
```

<a id="sym-1876009"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::DynamicNodeManagerLink

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 866 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::DynamicNodeManagerLink()
```

Явное объявление · строки 866–866

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1876010"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::foreachTopDownRecurse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 869 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::foreachTopDownRecurse(const NodeFilterOp & nodeFilterOp,ParentT & parent,bool threaded,size_t leafGrainSize,size_t)
```

AST · строки 869–874

```
872 Если (!mList.initNodeChildren(parent, nodeFilterOp, !threaded))
872   Завершает вызов без значения
873 Вызывает mList.foreachWithIndex(nodeFilterOp.op(), threaded, leafGrainSize)
```

<a id="sym-1876011"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::reduceTopDownRecurse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 877 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManagerLink::reduceTopDownRecurse(NodeFilterOp & nodeFilterOp,ParentT & parent,bool threaded,size_t leafGrainSize,size_t)
```

AST · строки 877–882

```
880 Если (!mList.initNodeChildren(parent, nodeFilterOp, !threaded))
880   Завершает вызов без значения
881 Вызывает mList.reduceWithIndex(nodeFilterOp.op(), threaded, leafGrainSize)
```

<a id="sym-1876012"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 902 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager(TreeOrLeafManagerT & tree)
```

AST · строки 902–902

```
902 Инициализирует — : mRoot(tree.root())
902 Пустое тело функции.
```

<a id="sym-1876013"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 904 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager(const DynamicNodeManager &)
```

Явное объявление · строки 904–904

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1876014"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 907 · function

```
const NonConstRootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::root() const
```

Границы Ctags · строки 907–907

```
907 Возвращает mRoot
```

<a id="sym-1876015"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 977 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::foreachTopDown(const NodeOp & op,bool threaded=true,size_t leafGrainSize=1,size_t nonLeafGrainSize=1)
```

Передаёт управление mChain.foreachTopDown с аргументами op, mRoot, threaded, leafGrainSize, nonLeafGrainSize. Сам вызов записан как отдельная инструкция.

AST · строки 977–981

```
980 Вызывает mChain.foreachTopDown(op, mRoot, threaded, leafGrainSize, nonLeafGrainSize)
```

<a id="sym-1876016"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1044 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::reduceTopDown(NodeOp & op,bool threaded=true,size_t leafGrainSize=1,size_t nonLeafGrainSize=1)
```

Передаёт управление mChain.reduceTopDown с аргументами op, mRoot, threaded, leafGrainSize, nonLeafGrainSize. Сам вызов записан как отдельная инструкция.

AST · строки 1044–1048

```
1047 Вызывает mChain.reduceTopDown(op, mRoot, threaded, leafGrainSize, nonLeafGrainSize)
```

<a id="sym-1876017"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1070 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager(TreeOrLeafManagerT & tree,bool=false)
```

AST · строки 1070–1070

```
1070 Инициализирует — : mRoot(tree.root())
1070 Пустое тело функции.
```

<a id="sym-1876018"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1072 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager(const NodeManager &)
```

Явное объявление · строки 1072–1072

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1876019"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1075 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::clear()
```

AST · строки 1075–1075

```
1075 Пустое тело функции.
```

<a id="sym-1876020"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::rebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1079 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::rebuild(bool=false)
```

AST · строки 1079–1079

```
1079 Пустое тело функции.
```

<a id="sym-1876021"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1082 · function

```
const RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::root() const
```

Границы Ctags · строки 1082–1082

```
1082 Возвращает mRoot
```

<a id="sym-1876022"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1085 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount() const
```

AST · строки 1085–1085

```
1085 Возвращает 0
```

<a id="sym-1876023"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1087 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount(Index) const
```

AST · строки 1087–1087

```
1087 Возвращает 0
```

<a id="sym-1876024"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1090 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachBottomUp(const NodeOp & op,bool,size_t)
```

Передаёт управление op с аргументами mRoot. Сам вызов записан как отдельная инструкция.

AST · строки 1090–1090

```
1090 Вызывает op(mRoot)
```

<a id="sym-1876025"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1093 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachTopDown(const NodeOp & op,bool,size_t)
```

Передаёт управление op с аргументами mRoot. Сам вызов записан как отдельная инструкция.

AST · строки 1093–1093

```
1093 Вызывает op(mRoot)
```

<a id="sym-1876026"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1096 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceBottomUp(NodeOp & op,bool,size_t)
```

Передаёт управление op с аргументами mRoot. Сам вызов записан как отдельная инструкция.

AST · строки 1096–1096

```
1096 Вызывает op(mRoot)
```

<a id="sym-1876027"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1099 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceTopDown(NodeOp & op,bool,size_t)
```

Передаёт управление op с аргументами mRoot. Сам вызов записан как отдельная инструкция.

AST · строки 1099–1099

```
1099 Вызывает op(mRoot)
```

<a id="sym-1876028"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1120 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager(TreeOrLeafManagerT & tree,bool serial=false)
```

AST · строки 1120–1124

```
1121 Инициализирует — : mRoot(tree.root())
1123 Вызывает this->rebuild(serial)
```

<a id="sym-1876029"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1126 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager(const NodeManager &)
```

Явное объявление · строки 1126–1126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1876030"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1129 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::clear()
```

Передаёт управление mList0.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1129–1129

```
1129 Вызывает mList0.clear()
```

<a id="sym-1876031"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::rebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1133 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::rebuild(bool=false)
```

Передаёт управление mList0.initRootChildren с аргументами mRoot. Сам вызов записан как отдельная инструкция.

AST · строки 1133–1133

```
1133 Вызывает mList0.initRootChildren(mRoot)
```

<a id="sym-1876032"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1136 · function

```
const RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::root() const
```

Границы Ctags · строки 1136–1136

```
1136 Возвращает mRoot
```

<a id="sym-1876033"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1139 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount() const
```

Возвращает результат mList0.nodeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1139–1139

```
1139 Возвращает mList0.nodeCount()
```

<a id="sym-1876034"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1143 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount(Index i) const
```

AST · строки 1143–1143

```
1143 Возвращает i==0 ? mList0.nodeCount() : 0
```

<a id="sym-1876035"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1146 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachBottomUp(const NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1146–1150

```
1148 Вызывает mList0.foreach(op, threaded, grainSize)
1149 Вызывает op(mRoot)
```

<a id="sym-1876036"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1153 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachTopDown(const NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1153–1157

```
1155 Вызывает op(mRoot)
1156 Вызывает mList0.foreach(op, threaded, grainSize)
```

<a id="sym-1876037"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1160 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceBottomUp(NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1160–1164

```
1162 Вызывает mList0.reduce(op, threaded, grainSize)
1163 Вызывает op(mRoot)
```

<a id="sym-1876038"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1167 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceTopDown(NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1167–1171

```
1169 Вызывает op(mRoot)
1170 Вызывает mList0.reduce(op, threaded, grainSize)
```

<a id="sym-1876039"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1198 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager(TreeOrLeafManagerT & tree,bool serial=false)
```

AST · строки 1198–1201

```
1198 Инициализирует — : mRoot(tree.root())
1200 Вызывает this->rebuild(serial)
```

<a id="sym-1876040"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1203 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager(const NodeManager &)
```

Явное объявление · строки 1203–1203

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1876041"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1206 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::clear()
```

AST · строки 1206–1206

```
1206 Вызывает mList0.clear()
1206 Вызывает mList1.clear()
```

<a id="sym-1876042"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::rebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1210 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::rebuild(bool serial=false)
```

AST · строки 1210–1214

```
1212 Вызывает mList1.initRootChildren(mRoot)
1213 Вызывает mList0.initNodeChildren(mList1, NodeFilter(), serial)
```

<a id="sym-1876043"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1217 · function

```
const RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::root() const
```

Границы Ctags · строки 1217–1217

```
1217 Возвращает mRoot
```

<a id="sym-1876044"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1220 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount() const
```

AST · строки 1220–1220

```
1220 Возвращает mList0.nodeCount() + mList1.nodeCount()
```

<a id="sym-1876045"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1224 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount(Index i) const
```

AST · строки 1224–1227

```
1226 Возвращает i==0 ? mList0.nodeCount() : i==1 ? mList1.nodeCount() : 0
```

<a id="sym-1876046"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1230 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachBottomUp(const NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1230–1235

```
1232 Вызывает mList0.foreach(op, threaded, grainSize)
1233 Вызывает mList1.foreach(op, threaded, grainSize)
1234 Вызывает op(mRoot)
```

<a id="sym-1876047"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1238 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachTopDown(const NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1238–1243

```
1240 Вызывает op(mRoot)
1241 Вызывает mList1.foreach(op, threaded, grainSize)
1242 Вызывает mList0.foreach(op, threaded, grainSize)
```

<a id="sym-1876048"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1246 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceBottomUp(NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1246–1251

```
1248 Вызывает mList0.reduce(op, threaded, grainSize)
1249 Вызывает mList1.reduce(op, threaded, grainSize)
1250 Вызывает op(mRoot)
```

<a id="sym-1876049"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1254 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceTopDown(NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1254–1259

```
1256 Вызывает op(mRoot)
1257 Вызывает mList1.reduce(op, threaded, grainSize)
1258 Вызывает mList0.reduce(op, threaded, grainSize)
```

<a id="sym-1876050"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1291 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager(TreeOrLeafManagerT & tree,bool serial=false)
```

AST · строки 1291–1294

```
1291 Инициализирует — : mRoot(tree.root())
1293 Вызывает this->rebuild(serial)
```

<a id="sym-1876051"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1296 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager(const NodeManager &)
```

Явное объявление · строки 1296–1296

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1876052"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1299 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::clear()
```

AST · строки 1299–1299

```
1299 Вызывает mList0.clear()
1299 Вызывает mList1.clear()
1299 Вызывает mList2.clear()
```

<a id="sym-1876053"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::rebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1303 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::rebuild(bool serial=false)
```

AST · строки 1303–1308

```
1305 Вызывает mList2.initRootChildren(mRoot)
1306 Вызывает mList1.initNodeChildren(mList2, NodeFilter(), serial)
1307 Вызывает mList0.initNodeChildren(mList1, NodeFilter(), serial)
```

<a id="sym-1876054"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1311 · function

```
const RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::root() const
```

Границы Ctags · строки 1311–1311

```
1311 Возвращает mRoot
```

<a id="sym-1876055"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1314 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount() const
```

AST · строки 1314–1314

```
1314 Возвращает mList0.nodeCount()+mList1.nodeCount()+mList2.nodeCount()
```

<a id="sym-1876056"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1318 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount(Index i) const
```

AST · строки 1318–1322

```
1320 Возвращает i==0 ? mList0.nodeCount() : i==1 ? mList1.nodeCount() : i==2 ? mList2.nodeCount() : 0
```

<a id="sym-1876057"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1325 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachBottomUp(const NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1325–1331

```
1327 Вызывает mList0.foreach(op, threaded, grainSize)
1328 Вызывает mList1.foreach(op, threaded, grainSize)
1329 Вызывает mList2.foreach(op, threaded, grainSize)
1330 Вызывает op(mRoot)
```

<a id="sym-1876058"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1334 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachTopDown(const NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1334–1340

```
1336 Вызывает op(mRoot)
1337 Вызывает mList2.foreach(op, threaded, grainSize)
1338 Вызывает mList1.foreach(op, threaded, grainSize)
1339 Вызывает mList0.foreach(op, threaded, grainSize)
```

<a id="sym-1876059"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1343 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceBottomUp(NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1343–1349

```
1345 Вызывает mList0.reduce(op, threaded, grainSize)
1346 Вызывает mList1.reduce(op, threaded, grainSize)
1347 Вызывает mList2.reduce(op, threaded, grainSize)
1348 Вызывает op(mRoot)
```

<a id="sym-1876060"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1352 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceTopDown(NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1352–1358

```
1354 Вызывает op(mRoot)
1355 Вызывает mList2.reduce(op, threaded, grainSize)
1356 Вызывает mList1.reduce(op, threaded, grainSize)
1357 Вызывает mList0.reduce(op, threaded, grainSize)
```

<a id="sym-1876061"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1394 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager(TreeOrLeafManagerT & tree,bool serial=false)
```

AST · строки 1394–1397

```
1394 Инициализирует — : mRoot(tree.root())
1396 Вызывает this->rebuild(serial)
```

<a id="sym-1876062"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1399 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::NodeManager(const NodeManager &)
```

Явное объявление · строки 1399–1399

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1876063"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1402 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::clear()
```

AST · строки 1402–1402

```
1402 Вызывает mList0.clear()
1402 Вызывает mList1.clear()
1402 Вызывает mList2.clear()
1402 Вызывает mList3.clear()
```

<a id="sym-1876064"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::rebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1406 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::rebuild(bool serial=false)
```

AST · строки 1406–1412

```
1408 Вызывает mList3.initRootChildren(mRoot)
1409 Вызывает mList2.initNodeChildren(mList3, NodeFilter(), serial)
1410 Вызывает mList1.initNodeChildren(mList2, NodeFilter(), serial)
1411 Вызывает mList0.initNodeChildren(mList1, NodeFilter(), serial)
```

<a id="sym-1876065"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1415 · function

```
const RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::root() const
```

Границы Ctags · строки 1415–1415

```
1415 Возвращает mRoot
```

<a id="sym-1876066"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1418 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount() const
```

AST · строки 1418–1422

```
1420 Возвращает mList0.nodeCount() + mList1.nodeCount() + mList2.nodeCount() + mList3.nodeCount()
```

<a id="sym-1876067"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1426 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::nodeCount(Index i) const
```

AST · строки 1426–1430

```
1428 Возвращает i==0 ? mList0.nodeCount() : i==1 ? mList1.nodeCount() : i==2 ? mList2.nodeCount() : i==3 ? mList3.nodeCount() : 0
```

<a id="sym-1876068"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1433 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachBottomUp(const NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1433–1440

```
1435 Вызывает mList0.foreach(op, threaded, grainSize)
1436 Вызывает mList1.foreach(op, threaded, grainSize)
1437 Вызывает mList2.foreach(op, threaded, grainSize)
1438 Вызывает mList3.foreach(op, threaded, grainSize)
1439 Вызывает op(mRoot)
```

<a id="sym-1876069"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1443 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::foreachTopDown(const NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1443–1450

```
1445 Вызывает op(mRoot)
1446 Вызывает mList3.foreach(op, threaded, grainSize)
1447 Вызывает mList2.foreach(op, threaded, grainSize)
1448 Вызывает mList1.foreach(op, threaded, grainSize)
1449 Вызывает mList0.foreach(op, threaded, grainSize)
```

<a id="sym-1876070"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceBottomUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1453 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceBottomUp(NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1453–1460

```
1455 Вызывает mList0.reduce(op, threaded, grainSize)
1456 Вызывает mList1.reduce(op, threaded, grainSize)
1457 Вызывает mList2.reduce(op, threaded, grainSize)
1458 Вызывает mList3.reduce(op, threaded, grainSize)
1459 Вызывает op(mRoot)
```

<a id="sym-1876071"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1463 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeManager::reduceTopDown(NodeOp & op,bool threaded=true,size_t grainSize=1)
```

AST · строки 1463–1470

```
1465 Вызывает op(mRoot)
1466 Вызывает mList3.reduce(op, threaded, grainSize)
1467 Вызывает mList2.reduce(op, threaded, grainSize)
1468 Вызывает mList1.reduce(op, threaded, grainSize)
1469 Вызывает mList0.reduce(op, threaded, grainSize)
```

<a id="sym-1876072"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1510 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager(TreeOrLeafManagerT & tree)
```

AST · строки 1510–1510

```
1510 Инициализирует — : mRoot(tree.root())
1510 Пустое тело функции.
```

<a id="sym-1876073"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1512 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager(const DynamicNodeManager &)
```

Явное объявление · строки 1512–1512

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1876074"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1515 · function

```
const RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::root() const
```

Границы Ctags · строки 1515–1515

```
1515 Возвращает mRoot
```

<a id="sym-1876075"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1518 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::foreachTopDown(const NodeOp & op,bool=true,size_t=1)
```

AST · строки 1518–1522

```
1521 Если (!op(mRoot, /*index=*/0))
1521   Завершает вызов без значения
```

<a id="sym-1876076"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1525 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::reduceTopDown(NodeOp & op,bool=true,size_t=1)
```

AST · строки 1525–1529

```
1528 Если (!op(mRoot, /*index=*/0))
1528   Завершает вызов без значения
```

<a id="sym-1876077"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1552 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager(TreeOrLeafManagerT & tree)
```

AST · строки 1552–1552

```
1552 Инициализирует — : mRoot(tree.root())
1552 Пустое тело функции.
```

<a id="sym-1876078"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1554 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager(const DynamicNodeManager &)
```

Явное объявление · строки 1554–1554

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1876079"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1557 · function

```
const RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::root() const
```

Границы Ctags · строки 1557–1557

```
1557 Возвращает mRoot
```

<a id="sym-1876080"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1560 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::foreachTopDown(const NodeOp & op,bool threaded=true,size_t leafGrainSize=1,size_t=1)
```

AST · строки 1560–1569

```
1564 Если (!op(mRoot, /*index=*/0))
1564   Завершает вызов без значения
1566 Если (!mList0.initRootChildren(mRoot))
1566   Завершает вызов без значения
1567 Объявляет — ForeachFilterOp<NodeOp> nodeOp(op, mList0.nodeCount());
1568 Вызывает mList0.foreachWithIndex(nodeOp, threaded, leafGrainSize)
```

<a id="sym-1876081"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1572 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::reduceTopDown(NodeOp & op,bool threaded=true,size_t leafGrainSize=1,size_t=1)
```

AST · строки 1572–1581

```
1576 Если (!op(mRoot, /*index=*/0))
1576   Завершает вызов без значения
1578 Если (!mList0.initRootChildren(mRoot))
1578   Завершает вызов без значения
1579 Объявляет — ReduceFilterOp<NodeOp> nodeOp(op, mList0.nodeCount());
1580 Вызывает mList0.reduceWithIndex(nodeOp, threaded, leafGrainSize)
```

<a id="sym-1876082"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1608 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager(TreeOrLeafManagerT & tree)
```

AST · строки 1608–1608

```
1608 Инициализирует — : mRoot(tree.root())
1608 Пустое тело функции.
```

<a id="sym-1876083"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1610 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager(const DynamicNodeManager &)
```

Явное объявление · строки 1610–1610

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1876084"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1613 · function

```
const RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::root() const
```

Границы Ctags · строки 1613–1613

```
1613 Возвращает mRoot
```

<a id="sym-1876085"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1616 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::foreachTopDown(const NodeOp & op,bool threaded=true,size_t leafGrainSize=1,size_t nonLeafGrainSize=1)
```

AST · строки 1616–1628

```
1620 Если (!op(mRoot, /*index=*/0))
1620   Завершает вызов без значения
1622 Если (!mList1.initRootChildren(mRoot))
1622   Завершает вызов без значения
1623 Объявляет — ForeachFilterOp<NodeOp> nodeOp(op, mList1.nodeCount());
1624 Вызывает mList1.foreachWithIndex(nodeOp, threaded, nonLeafGrainSize)
1626 Если (!mList0.initNodeChildren(mList1, nodeOp, !threaded))
1626   Завершает вызов без значения
1627 Вызывает mList0.foreachWithIndex(op, threaded, leafGrainSize)
```

<a id="sym-1876086"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1631 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::reduceTopDown(NodeOp & op,bool threaded=true,size_t leafGrainSize=1,size_t nonLeafGrainSize=1)
```

AST · строки 1631–1643

```
1635 Если (!op(mRoot, /*index=*/0))
1635   Завершает вызов без значения
1637 Если (!mList1.initRootChildren(mRoot))
1637   Завершает вызов без значения
1638 Объявляет — ReduceFilterOp<NodeOp> nodeOp(op, mList1.nodeCount());
1639 Вызывает mList1.reduceWithIndex(nodeOp, threaded, nonLeafGrainSize)
1641 Если (!mList0.initNodeChildren(mList1, nodeOp, !threaded))
1641   Завершает вызов без значения
1642 Вызывает mList0.reduceWithIndex(op, threaded, leafGrainSize)
```

<a id="sym-1876087"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1675 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager(TreeOrLeafManagerT & tree)
```

AST · строки 1675–1675

```
1675 Инициализирует — : mRoot(tree.root())
1675 Пустое тело функции.
```

<a id="sym-1876088"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1677 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager(const DynamicNodeManager &)
```

Явное объявление · строки 1677–1677

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1876089"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1680 · function

```
const RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::root() const
```

Границы Ctags · строки 1680–1680

```
1680 Возвращает mRoot
```

<a id="sym-1876090"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1683 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::foreachTopDown(const NodeOp & op,bool threaded=true,size_t leafGrainSize=1,size_t nonLeafGrainSize=1)
```

AST · строки 1683–1699

```
1687 Если (!op(mRoot, /*index=*/0))
1687   Завершает вызов без значения
1689 Если (!mList2.initRootChildren(mRoot))
1689   Завершает вызов без значения
1690 Объявляет — ForeachFilterOp<NodeOp> nodeOp2(op, mList2.nodeCount());
1691 Вызывает mList2.foreachWithIndex(nodeOp2, threaded, nonLeafGrainSize)
1693 Если (!mList1.initNodeChildren(mList2, nodeOp2, !threaded))
1693   Завершает вызов без значения
1694 Объявляет — ForeachFilterOp<NodeOp> nodeOp1(op, mList1.nodeCount());
1695 Вызывает mList1.foreachWithIndex(nodeOp1, threaded, nonLeafGrainSize)
1697 Если (!mList0.initNodeChildren(mList1, nodeOp1, !threaded))
1697   Завершает вызов без значения
1698 Вызывает mList0.foreachWithIndex(op, threaded, leafGrainSize)
```

<a id="sym-1876091"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1702 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::reduceTopDown(NodeOp & op,bool threaded=true,size_t leafGrainSize=1,size_t nonLeafGrainSize=1)
```

AST · строки 1702–1718

```
1706 Если (!op(mRoot, /*index=*/0))
1706   Завершает вызов без значения
1708 Если (!mList2.initRootChildren(mRoot))
1708   Завершает вызов без значения
1709 Объявляет — ReduceFilterOp<NodeOp> nodeOp2(op, mList2.nodeCount());
1710 Вызывает mList2.reduceWithIndex(nodeOp2, threaded, nonLeafGrainSize)
1712 Если (!mList1.initNodeChildren(mList2, nodeOp2, !threaded))
1712   Завершает вызов без значения
1713 Объявляет — ReduceFilterOp<NodeOp> nodeOp1(op, mList1.nodeCount());
1714 Вызывает mList1.reduceWithIndex(nodeOp1, threaded, nonLeafGrainSize)
1716 Если (!mList0.initNodeChildren(mList1, nodeOp1, !threaded))
1716   Завершает вызов без значения
1717 Вызывает mList0.reduceWithIndex(op, threaded, leafGrainSize)
```

<a id="sym-1876092"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1754 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager(TreeOrLeafManagerT & tree)
```

AST · строки 1754–1754

```
1754 Инициализирует — : mRoot(tree.root())
1754 Пустое тело функции.
```

<a id="sym-1876093"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1756 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::DynamicNodeManager(const DynamicNodeManager &)
```

Явное объявление · строки 1756–1756

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1876094"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1759 · function

```
const RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::root() const
```

Границы Ctags · строки 1759–1759

```
1759 Возвращает mRoot
```

<a id="sym-1876095"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::foreachTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1762 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::foreachTopDown(const NodeOp & op,bool threaded=true,size_t leafGrainSize=1,size_t nonLeafGrainSize=1)
```

AST · строки 1762–1782

```
1766 Если (!op(mRoot, /*index=*/0))
1766   Завершает вызов без значения
1768 Если (!mList3.initRootChildren(mRoot))
1768   Завершает вызов без значения
1769 Объявляет — ForeachFilterOp<NodeOp> nodeOp3(op, mList3.nodeCount());
1770 Вызывает mList3.foreachWithIndex(nodeOp3, threaded, nonLeafGrainSize)
1772 Если (!mList2.initNodeChildren(mList3, nodeOp3, !threaded))
1772   Завершает вызов без значения
1773 Объявляет — ForeachFilterOp<NodeOp> nodeOp2(op, mList2.nodeCount());
1774 Вызывает mList2.foreachWithIndex(nodeOp2, threaded, nonLeafGrainSize)
1776 Если (!mList1.initNodeChildren(mList2, nodeOp2, !threaded))
1776   Завершает вызов без значения
1777 Объявляет — ForeachFilterOp<NodeOp> nodeOp1(op, mList1.nodeCount());
1778 Вызывает mList1.foreachWithIndex(nodeOp1, threaded, nonLeafGrainSize)
1780 Если (!mList0.initNodeChildren(mList1, nodeOp1, !threaded))
1780   Завершает вызов без значения
1781 Вызывает mList0.foreachWithIndex(op, threaded, leafGrainSize)
```

<a id="sym-1876096"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::reduceTopDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeManager.h, строка 1785 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::DynamicNodeManager::reduceTopDown(NodeOp & op,bool threaded=true,size_t leafGrainSize=1,size_t nonLeafGrainSize=1)
```

AST · строки 1785–1805

```
1789 Если (!op(mRoot, /*index=*/0))
1789   Завершает вызов без значения
1791 Если (!mList3.initRootChildren(mRoot))
1791   Завершает вызов без значения
1792 Объявляет — ReduceFilterOp<NodeOp> nodeOp3(op, mList3.nodeCount());
1793 Вызывает mList3.reduceWithIndex(nodeOp3, threaded, nonLeafGrainSize)
1795 Если (!mList2.initNodeChildren(mList3, nodeOp3, !threaded))
1795   Завершает вызов без значения
1796 Объявляет — ReduceFilterOp<NodeOp> nodeOp2(op, mList2.nodeCount());
1797 Вызывает mList2.reduceWithIndex(nodeOp2, threaded, nonLeafGrainSize)
1799 Если (!mList1.initNodeChildren(mList2, nodeOp2, !threaded))
1799   Завершает вызов без значения
1800 Объявляет — ReduceFilterOp<NodeOp> nodeOp1(op, mList1.nodeCount());
1801 Вызывает mList1.reduceWithIndex(nodeOp1, threaded, nonLeafGrainSize)
1803 Если (!mList0.initNodeChildren(mList1, nodeOp1, !threaded))
1803   Завершает вызов без значения
1804 Вызывает mList0.reduceWithIndex(op, threaded, leafGrainSize)
```

<a id="sym-1876097"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::NodeUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeUnion.h, строка 38 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::NodeUnion()
```

AST · строки 38–38

```
38 Инициализирует — : mChild(nullptr), mValue()
38 Пустое тело функции.
```

<a id="sym-1876098"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::getChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeUnion.h, строка 40 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::getChild() const
```

AST · строки 40–40

```
40 Возвращает mChild
```

<a id="sym-1876099"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::setChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeUnion.h, строка 41 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::setChild(ChildT * child)
```

Выполняет присваивание mChild из child. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в mChild значение child
```

<a id="sym-1876100"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeUnion.h, строка 43 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::getValue() const
```

Границы Ctags · строки 43–43

```
43 Возвращает mValue
```

<a id="sym-1876101"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeUnion.h, строка 44 · function

```
ValueT & openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::getValue()
```

Границы Ctags · строки 44–44

```
44 Возвращает mValue
```

<a id="sym-1876102"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeUnion.h, строка 45 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::setValue(const ValueT & val)
```

Выполняет присваивание mValue из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в mValue значение val
```

<a id="sym-1876103"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::NodeUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeUnion.h, строка 67 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::NodeUnion()
```

AST · строки 67–67

```
67 Инициализирует — : mChild(nullptr)
67 Пустое тело функции.
```

<a id="sym-1876104"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::getChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeUnion.h, строка 69 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::getChild() const
```

AST · строки 69–69

```
69 Возвращает mChild
```

<a id="sym-1876105"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::setChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeUnion.h, строка 70 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::setChild(ChildT * child)
```

Выполняет присваивание mChild из child. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в mChild значение child
```

<a id="sym-1876106"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeUnion.h, строка 72 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::getValue() const
```

Границы Ctags · строки 72–72

```
72 Возвращает mValue
```

<a id="sym-1876107"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeUnion.h, строка 73 · function

```
ValueT & openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::getValue()
```

Границы Ctags · строки 73–73

```
73 Возвращает mValue
```

<a id="sym-1876108"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/NodeUnion.h, строка 74 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeUnion::setValue(const ValueT & val)
```

Выполняет присваивание mValue из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в mValue значение val
```

<a id="sym-1876109"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 71 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876353)

Комментарий исходника

```
Construct a new tree with a background value of 0.
```

<a id="sym-1876110"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 74 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode(const ValueType & background)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876354)

Комментарий исходника

```
Construct a new tree with the given background value.
```

<a id="sym-1876111"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 76 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode(const RootNode & other)
```

AST · строки 76–76

```
76 Записывает в *this значение other
```

<a id="sym-1876112"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 85 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode(const RootNode<OtherChildType> & other)
```

AST · строки 85–85

```
85 Записывает в *this значение other
```

<a id="sym-1876113"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 96 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode(const RootNode<OtherChildType> & other,const ValueType & background,const ValueType & foreground,TopologyCopy)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876355)

Комментарий исходника

```
@brief Construct a new tree that reproduces the topology and active states of
another tree (which may have a different ValueType), but not the other tree's values.
@details All tiles and voxels that are active in the other tree are set to
@a foreground in the new tree, and all inactive tiles and voxels are set to @a background.
@param other       the root node of a tree having (possibly) a different ValueType
@param background  the value to which inactive tiles and voxels are initialized
@param foreground  the value to which active tiles and voxels are initialized
@throw TypeError if the other tree's configuration doesn't match this tree's.
```

<a id="sym-1876114"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 110 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode(const RootNode<OtherChildType> & other,const ValueType & background,TopologyCopy)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876356)

Комментарий исходника

```
@brief Construct a new tree that reproduces the topology and active states of
another tree (which may have a different ValueType), but not the other tree's values.
All tiles and voxels in the new tree are set to @a background regardless of
their active states in the other tree.
@param other       the root node of a tree having (possibly) a different ValueType
@param background  the value to which inactive tiles and voxels are initialized
@note This copy constructor is generally faster than the one that takes both
a foreground and a background value.  Its main application is in multithreaded
operations where the topology of the output tree exactly matches the input tree.
@throw TypeError if the other tree's configuration doesn't match this tree's.
```

<a id="sym-1876115"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 113 · prototype

```
RootNode & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::operator =(const RootNode & other)
```

Комментарий исходника

```
@brief Copy a root node of the same type as this node.
```

<a id="sym-1876116"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 122 · prototype

```
RootNode & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::operator =(const RootNode<OtherChildType> & other)
```

Комментарий исходника

```
@brief Copy a root node of the same tree configuration as this node
but a different ValueType.
@throw TypeError if the other tree's configuration doesn't match this tree's.
@note This node's ValueType must be constructible from the other node's ValueType.
For example, a root node with values of type float can be assigned to a root node
with values of type Vec3s, because a Vec3s can be constructed from a float.
But a Vec3s root node cannot be assigned to a float root node.
```

<a id="sym-1876117"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::~RootNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 124 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::~RootNode()
```

Передаёт управление this->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 124–124

```
124 Вызывает this->clear()
```

<a id="sym-1876118"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::Tile::Tile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 128 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::Tile::Tile()
```

AST · строки 128–128

```
128 Инициализирует — : value(zeroVal<ValueType>()), active(false)
128 Пустое тело функции.
```

<a id="sym-1876119"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::Tile::Tile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 129 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::Tile::Tile(const ValueType & v,bool b)
```

AST · строки 129–129

```
129 Инициализирует — : value(v), active(b)
129 Пустое тело функции.
```

<a id="sym-1876120"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::NodeStruct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 139 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::NodeStruct()
```

AST · строки 139–139

```
139 Инициализирует — : child(nullptr)
139 Пустое тело функции.
```

<a id="sym-1876121"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::NodeStruct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 140 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::NodeStruct(ChildType & c)
```

AST · строки 140–140

```
140 Инициализирует — : child(&c)
140 Пустое тело функции.
```

<a id="sym-1876122"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::NodeStruct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 141 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::NodeStruct(const Tile & t)
```

AST · строки 141–141

```
141 Инициализирует — : child(nullptr), tile(t)
141 Пустое тело функции.
```

<a id="sym-1876123"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::NodeStruct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 142 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::NodeStruct(const NodeStruct &)
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1876124"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::NodeStruct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 143 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::NodeStruct(NodeStruct &&)
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1876125"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 144 · prototype

```
NodeStruct & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::operator =(const NodeStruct &)
```

Явное объявление · строки 144–144

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1876126"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::~NodeStruct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 145 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::~NodeStruct()
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-1876127"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::isChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 147 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::isChild() const
```

Результат определяет оператор != для левого операнда child и правого операнда nullptr.

AST · строки 147–147

```
147 Возвращает child != nullptr
```

<a id="sym-1876128"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::isTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 148 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::isTile() const
```

Результат определяет оператор == для левого операнда child и правого операнда nullptr.

AST · строки 148–148

```
148 Возвращает child == nullptr
```

<a id="sym-1876129"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::isTileOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 149 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::isTileOff() const
```

AST · строки 149–149

```
149 Возвращает isTile() && !tile.active
```

<a id="sym-1876130"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::isTileOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 150 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::isTileOn() const
```

AST · строки 150–150

```
150 Возвращает isTile() && tile.active
```

<a id="sym-1876131"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 152 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::set(ChildType & c)
```

AST · строки 152–152

```
152 Операция — delete child
152 Записывает в child значение &c
```

<a id="sym-1876132"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 153 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::set(const Tile & t)
```

AST · строки 153–153

```
153 Операция — delete child
153 Записывает в child значение nullptr
153 Записывает в tile значение t
```

<a id="sym-1876133"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::steal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 154 · function

```
ChildType & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NodeStruct::steal(const Tile & t)
```

Границы Ctags · строки 154–154

```
154 Объявляет — ChildType* c=child;
154 Записывает в child значение nullptr
154 Записывает в tile значение t
154 Возвращает *c
```

<a id="sym-1876134"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 165 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setTile(const MapIter & i,const Tile & t)
```

Передаёт управление i->second.set с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 165–165

```
165 Вызывает i->second.set(t)
```

<a id="sym-1876135"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 166 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setChild(const MapIter & i,ChildType & c)
```

Передаёт управление i->second.set с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 166–166

```
166 Вызывает i->second.set(c)
```

<a id="sym-1876136"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 167 · function

```
Tile & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getTile(const MapIter & i)
```

Границы Ctags · строки 167–167

```
167 Возвращает i->second.tile
```

<a id="sym-1876137"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 168 · function

```
const Tile & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getTile(const MapCIter & i)
```

Границы Ctags · строки 168–168

```
168 Возвращает i->second.tile
```

<a id="sym-1876138"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 169 · function

```
ChildType & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getChild(const MapIter & i)
```

Границы Ctags · строки 169–169

```
169 Возвращает *(i->second.child)
```

<a id="sym-1876139"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 170 · function

```
const ChildType & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getChild(const MapCIter & i)
```

Границы Ctags · строки 170–170

```
170 Возвращает *(i->second.child)
```

<a id="sym-1876140"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::stealChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 171 · function

```
ChildType & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::stealChild(const MapIter & i,const Tile & t)
```

Возвращает результат i->second.steal с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 171–171

```
171 Возвращает i->second.steal(t)
```

<a id="sym-1876141"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::stealChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 172 · function

```
const ChildType & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::stealChild(const MapCIter & i,const Tile & t)
```

Возвращает результат i->second.steal с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 172–172

```
172 Возвращает i->second.steal(t)
```

<a id="sym-1876142"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 174 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isChild(const MapCIter & i)
```

Возвращает результат i->second.isChild без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает i->second.isChild()
```

<a id="sym-1876143"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 175 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isChild(const MapIter & i)
```

Возвращает результат i->second.isChild без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает i->second.isChild()
```

<a id="sym-1876144"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 176 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isTile(const MapCIter & i)
```

Возвращает результат i->second.isTile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает i->second.isTile()
```

<a id="sym-1876145"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 177 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isTile(const MapIter & i)
```

Возвращает результат i->second.isTile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает i->second.isTile()
```

<a id="sym-1876146"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isTileOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 178 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isTileOff(const MapCIter & i)
```

Возвращает результат i->second.isTileOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает i->second.isTileOff()
```

<a id="sym-1876147"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isTileOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 179 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isTileOff(const MapIter & i)
```

Возвращает результат i->second.isTileOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает i->second.isTileOff()
```

<a id="sym-1876148"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isTileOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 180 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isTileOn(const MapCIter & i)
```

Возвращает результат i->second.isTileOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает i->second.isTileOn()
```

<a id="sym-1876149"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isTileOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 181 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isTileOn(const MapIter & i)
```

Возвращает результат i->second.isTileOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает i->second.isTileOn()
```

<a id="sym-1876150"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NullPred::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 184 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NullPred::test(const MapIter &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 184–184

```
184 Возвращает true
```

<a id="sym-1876151"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NullPred::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 185 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::NullPred::test(const MapCIter &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 185–185

```
185 Возвращает true
```

<a id="sym-1876152"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueOnPred::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 188 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueOnPred::test(const MapIter & i)
```

Возвращает результат isTileOn с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает isTileOn(i)
```

<a id="sym-1876153"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueOnPred::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 189 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueOnPred::test(const MapCIter & i)
```

Возвращает результат isTileOn с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает isTileOn(i)
```

<a id="sym-1876154"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueOffPred::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 192 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueOffPred::test(const MapIter & i)
```

Возвращает результат isTileOff с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает isTileOff(i)
```

<a id="sym-1876155"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueOffPred::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 193 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueOffPred::test(const MapCIter & i)
```

Возвращает результат isTileOff с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает isTileOff(i)
```

<a id="sym-1876156"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueAllPred::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 196 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueAllPred::test(const MapIter & i)
```

Возвращает результат isTile с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает isTile(i)
```

<a id="sym-1876157"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueAllPred::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 197 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueAllPred::test(const MapCIter & i)
```

Возвращает результат isTile с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает isTile(i)
```

<a id="sym-1876158"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildOnPred::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 200 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildOnPred::test(const MapIter & i)
```

Возвращает результат isChild с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает isChild(i)
```

<a id="sym-1876159"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildOnPred::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 201 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildOnPred::test(const MapCIter & i)
```

Возвращает результат isChild с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает isChild(i)
```

<a id="sym-1876160"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildOffPred::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 204 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildOffPred::test(const MapIter & i)
```

Возвращает результат isTile с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает isTile(i)
```

<a id="sym-1876161"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildOffPred::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 205 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildOffPred::test(const MapCIter & i)
```

Возвращает результат isTile с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает isTile(i)
```

<a id="sym-1876162"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 215 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::operator ==(const BaseIter & other) const
```

AST · строки 215–218

```
217 Возвращает (mParentNode == other.mParentNode) && (mIter == other.mIter)
```

<a id="sym-1876163"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 219 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::operator !=(const BaseIter & other) const
```

AST · строки 219–219

```
219 Возвращает !(*this == other)
```

<a id="sym-1876164"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::getParentNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 221 · function

```
RootNodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::getParentNode() const
```

AST · строки 221–221

```
221 Возвращает mParentNode
```

<a id="sym-1876165"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::parent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 223 · function

```
RootNodeT & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::parent() const
```

Границы Ctags · строки 223–227

```
225 Если (!mParentNode)
225   Вызывает OPENVDB_THROW(ValueError, "iterator references a null parent node")
226 Возвращает *mParentNode
```

<a id="sym-1876166"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 229 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::test() const
```

AST · строки 229–229

```
229 Вызывает OPENVDB_ASSERT(mParentNode)
229 Возвращает mIter != mParentNode->mTable.end()
```

<a id="sym-1876167"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 230 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::operator bool() const
```

Возвращает результат this->test без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 230–230

```
230 Возвращает this->test()
```

<a id="sym-1876168"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 232 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::increment()
```

AST · строки 232–232

```
232 Если (this->test())
232   Операция — ++mIter
232 Вызывает this->skip()
```

<a id="sym-1876169"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 233 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::next()
```

AST · строки 233–233

```
233 Вызывает this->increment()
233 Возвращает this->test()
```

<a id="sym-1876170"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 234 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::increment(Index n)
```

AST · строки 234–234

```
234 Цикл — for (Index i = 0; i < n && this->next(); ++i)
```

<a id="sym-1876171"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 238 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::pos() const
```

AST · строки 238–241

```
240 Возвращает !mParentNode ? 0U : Index(std::distance(mParentNode->mTable.begin(), mIter))
```

<a id="sym-1876172"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 243 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::isValueOn() const
```

Возвращает результат RootNodeT::isTileOn с аргументами mIter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает RootNodeT::isTileOn(mIter)
```

<a id="sym-1876173"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::isValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 244 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::isValueOff() const
```

Возвращает результат RootNodeT::isTileOff с аргументами mIter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает RootNodeT::isTileOff(mIter)
```

<a id="sym-1876174"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 245 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::setValueOn(bool on=true) const
```

Выполняет присваивание mIter->second.tile.active из on. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–245

```
245 Записывает в mIter->second.tile.active значение on
```

<a id="sym-1876175"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 246 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::setValueOff() const
```

Выполняет присваивание mIter->second.tile.active из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–246

```
246 Записывает в mIter->second.tile.active значение false
```

<a id="sym-1876176"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 249 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::getCoord() const
```

AST · строки 249–249

```
249 Возвращает mIter->first
```

<a id="sym-1876177"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 251 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::getCoord(Coord & xyz) const
```

AST · строки 251–251

```
251 Записывает в xyz значение this->getCoord()
```

<a id="sym-1876178"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::BaseIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 254 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::BaseIter()
```

AST · строки 254–254

```
254 Инициализирует — : mParentNode(nullptr)
254 Пустое тело функции.
```

<a id="sym-1876179"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::BaseIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 255 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::BaseIter(RootNodeT & parent,const MapIterT & iter)
```

AST · строки 255–255

```
255 Инициализирует — : mParentNode(&parent), mIter(iter)
255 Пустое тело функции.
```

<a id="sym-1876180"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::skip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 257 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::BaseIter::skip()
```

AST · строки 257–257

```
257 Цикл с условием — while (this->test() && !FilterPredT::test(mIter))
257   Операция — ++mIter
```

<a id="sym-1876181"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildIter::ChildIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 276 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildIter::ChildIter()
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-1876182"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildIter::ChildIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 277 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildIter::ChildIter(RootNodeT & parent,const MapIterT & iter)
```

AST · строки 277–277

```
277 Инициализирует — : BaseT(parent, iter)
277 Вызывает BaseT::skip()
```

<a id="sym-1876183"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildIter::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 279 · function

```
ChildIter & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildIter::operator ++()
```

Границы Ctags · строки 279–279

```
279 Вызывает BaseT::increment()
279 Возвращает *this
```

<a id="sym-1876184"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildIter::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 281 · function

```
ChildNodeT & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildIter::getValue() const
```

Возвращает результат getChild с аргументами mIter. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 281–281

```
281 Возвращает getChild(mIter)
```

<a id="sym-1876185"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildIter::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 282 · function

```
ChildNodeT & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildIter::operator *() const
```

Возвращает результат this->getValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 282–282

```
282 Возвращает this->getValue()
```

<a id="sym-1876186"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildIter::operator ->

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 283 · function

```
ChildNodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ChildIter::operator ->() const
```

AST · строки 283–283

```
283 Возвращает &this->getValue()
```

<a id="sym-1876187"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::ValueIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 297 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::ValueIter()
```

AST · строки 297–297

```
297 Пустое тело функции.
```

<a id="sym-1876188"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::ValueIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 298 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::ValueIter(RootNodeT & parent,const MapIterT & iter)
```

AST · строки 298–298

```
298 Инициализирует — : BaseT(parent, iter)
298 Вызывает BaseT::skip()
```

<a id="sym-1876189"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 300 · function

```
ValueIter & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::operator ++()
```

Границы Ctags · строки 300–300

```
300 Вызывает BaseT::increment()
300 Возвращает *this
```

<a id="sym-1876190"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 302 · function

```
ValueT & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::getValue() const
```

Границы Ctags · строки 302–302

```
302 Возвращает getTile(mIter).value
```

<a id="sym-1876191"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 303 · function

```
ValueT & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::operator *() const
```

Возвращает результат this->getValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 303–303

```
303 Возвращает this->getValue()
```

<a id="sym-1876192"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::operator ->

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 304 · function

```
ValueT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::operator ->() const
```

AST · строки 304–304

```
304 Возвращает &(this->getValue())
```

<a id="sym-1876193"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 306 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::setValue(const ValueT & v) const
```

AST · строки 306–306

```
306 Вызывает OPENVDB_ASSERT(isTile(mIter))
306 Записывает в getTile(mIter).value значение v
```

<a id="sym-1876194"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 309 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::ValueIter::modifyValue(const ModifyOp & op) const
```

AST · строки 309–313

```
311 Вызывает OPENVDB_ASSERT(isTile(mIter))
312 Вызывает op(getTile(mIter).value)
```

<a id="sym-1876195"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::DenseIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 329 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::DenseIter()
```

AST · строки 329–329

```
329 Пустое тело функции.
```

<a id="sym-1876196"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::DenseIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 330 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::DenseIter(RootNodeT & parent,const MapIterT & iter)
```

AST · строки 330–330

```
330 Инициализирует — : BaseT(parent, iter)
330 Пустое тело функции.
```

<a id="sym-1876197"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 332 · function

```
DenseIter & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::operator ++()
```

Границы Ctags · строки 332–332

```
332 Вызывает BaseT::increment()
332 Возвращает *this
```

<a id="sym-1876198"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::isChildNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 334 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::isChildNode() const
```

Возвращает результат isChild с аргументами mIter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–334

```
334 Возвращает isChild(mIter)
```

<a id="sym-1876199"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::probeChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 336 · function

```
ChildNodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::probeChild(NonConstValueType & value) const
```

AST · строки 336–341

```
338 Если (isChild(mIter))
338   Возвращает &getChild(mIter)
339 Записывает в value значение getTile(mIter).value
340 Возвращает nullptr
```

<a id="sym-1876200"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::probeChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 342 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::probeChild(ChildNodeT * & child,NonConstValueType & value) const
```

AST · строки 342–346

```
344 Записывает в child значение this->probeChild(value)
345 Возвращает child != nullptr
```

<a id="sym-1876201"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 347 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::probeValue(NonConstValueType & value) const
```

AST · строки 347–347

```
347 Возвращает !this->probeChild(value)
```

<a id="sym-1876202"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::setChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 349 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::setChild(ChildNodeT & c) const
```

Передаёт управление RootNodeT::setChild с аргументами mIter, c. Сам вызов записан как отдельная инструкция.

AST · строки 349–349

```
349 Вызывает RootNodeT::setChild(mIter, c)
```

<a id="sym-1876203"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::setChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 350 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::setChild(ChildNodeT * c) const
```

AST · строки 350–350

```
350 Вызывает OPENVDB_ASSERT(c != nullptr)
350 Вызывает RootNodeT::setChild(mIter, *c)
```

<a id="sym-1876204"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 351 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::DenseIter::setValue(const ValueT & v) const
```

AST · строки 351–358

```
353 Если (isTile(mIter))
353   Записывает в getTile(mIter).value значение v
357 Иначе
357   Вызывает stealChild(mIter, Tile(v, /*active=*/true))
```

<a id="sym-1876205"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::cbeginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 377 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::cbeginChildOn() const
```

AST · строки 377–377

```
377 Возвращает ChildOnCIter(*this, mTable.begin())
```

<a id="sym-1876206"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::cbeginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 378 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::cbeginChildOff() const
```

AST · строки 378–378

```
378 Возвращает ChildOffCIter(*this, mTable.begin())
```

<a id="sym-1876207"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::cbeginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 379 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::cbeginChildAll() const
```

AST · строки 379–379

```
379 Возвращает ChildAllCIter(*this, mTable.begin())
```

<a id="sym-1876208"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 380 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginChildOn() const
```

Возвращает результат cbeginChildOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает cbeginChildOn()
```

<a id="sym-1876209"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 381 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginChildOff() const
```

Возвращает результат cbeginChildOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–381

```
381 Возвращает cbeginChildOff()
```

<a id="sym-1876210"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 382 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginChildAll() const
```

Возвращает результат cbeginChildAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–382

```
382 Возвращает cbeginChildAll()
```

<a id="sym-1876211"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 383 · function

```
ChildOnIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginChildOn()
```

AST · строки 383–383

```
383 Возвращает ChildOnIter(*this, mTable.begin())
```

<a id="sym-1876212"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 384 · function

```
ChildOffIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginChildOff()
```

AST · строки 384–384

```
384 Возвращает ChildOffIter(*this, mTable.begin())
```

<a id="sym-1876213"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 385 · function

```
ChildAllIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginChildAll()
```

AST · строки 385–385

```
385 Возвращает ChildAllIter(*this, mTable.begin())
```

<a id="sym-1876214"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::cbeginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 387 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::cbeginValueOn() const
```

AST · строки 387–387

```
387 Возвращает ValueOnCIter(*this, mTable.begin())
```

<a id="sym-1876215"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::cbeginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 388 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::cbeginValueOff() const
```

AST · строки 388–388

```
388 Возвращает ValueOffCIter(*this, mTable.begin())
```

<a id="sym-1876216"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::cbeginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 389 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::cbeginValueAll() const
```

AST · строки 389–389

```
389 Возвращает ValueAllCIter(*this, mTable.begin())
```

<a id="sym-1876217"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 390 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginValueOn() const
```

Возвращает результат cbeginValueOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–390

```
390 Возвращает cbeginValueOn()
```

<a id="sym-1876218"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 391 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginValueOff() const
```

Возвращает результат cbeginValueOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–391

```
391 Возвращает cbeginValueOff()
```

<a id="sym-1876219"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 392 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginValueAll() const
```

Возвращает результат cbeginValueAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–392

```
392 Возвращает cbeginValueAll()
```

<a id="sym-1876220"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 393 · function

```
ValueOnIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginValueOn()
```

AST · строки 393–393

```
393 Возвращает ValueOnIter(*this, mTable.begin())
```

<a id="sym-1876221"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 394 · function

```
ValueOffIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginValueOff()
```

AST · строки 394–394

```
394 Возвращает ValueOffIter(*this, mTable.begin())
```

<a id="sym-1876222"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 395 · function

```
ValueAllIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::beginValueAll()
```

AST · строки 395–395

```
395 Возвращает ValueAllIter(*this, mTable.begin())
```

<a id="sym-1876223"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 398 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::memUsage() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876380)

Комментарий исходника

```
Return the total amount of memory in bytes occupied by this node and its children.
```

<a id="sym-1876224"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::evalActiveBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 405 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::evalActiveBoundingBox(CoordBBox & bbox,bool visitVoxels=true) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876382)

Комментарий исходника

```
@brief Expand the specified bbox so it includes the active tiles of
this root node as well as all the active values in its child
nodes. If visitVoxels is false LeafNodes will be approximated
as dense, i.e. with all voxels active. Else the individual
active voxels are visited to produce a tight bbox.
```

<a id="sym-1876225"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getNodeBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 408 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getNodeBoundingBox()
```

Возвращает результат CoordBBox::inf без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–408

```
408 Возвращает CoordBBox::inf()
```

<a id="sym-1876226"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::transientData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 411 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::transientData() const
```

AST · строки 411–411

```
411 Возвращает mTransientData
```

<a id="sym-1876227"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setTransientData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 413 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setTransientData(Index32 transientData)
```

Выполняет присваивание mTransientData из transientData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 413–413

```
413 Записывает в mTransientData значение transientData
```

<a id="sym-1876228"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 427 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setBackground(const ValueType & value,bool updateChildNodes)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876362)

Комментарий исходника

```
@brief Change inactive tiles or voxels with a value equal to +/- the
old background to the specified value (with the same sign). Active values
are unchanged.

@param value The new background value
@param updateChildNodes If true the background values of the
child nodes is also updated. Else only the background value
stored in the RootNode itself is changed.

@note Instead of setting @a updateChildNodes to true, consider
using tools::changeBackground or
tools::changeLevelSetBackground which are multi-threaded!
```

<a id="sym-1876229"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::background

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 430 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::background() const
```

Границы Ctags · строки 430–430

```
430 Возвращает mBackground
```

<a id="sym-1876230"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isBackgroundTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 433 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isBackgroundTile(const Tile &) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876363)

Комментарий исходника

```
Return @c true if the given tile is inactive and has the background value.
```

<a id="sym-1876231"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isBackgroundTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 436 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isBackgroundTile(const MapIter &) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876364)

Комментарий исходника

```
@{
Return @c true if the given iterator points to an inactive tile with the background value.
```

<a id="sym-1876232"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isBackgroundTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 437 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isBackgroundTile(const MapCIter &) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876365)

<a id="sym-1876233"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::numBackgroundTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 441 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::RootNode::numBackgroundTiles() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876366)

Комментарий исходника

```
Return the number of background tiles.
```

<a id="sym-1876234"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::eraseBackgroundTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 444 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::RootNode::eraseBackgroundTiles()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876367)

Комментарий исходника

```
@brief Remove all background tiles.
@return the number of tiles removed.
```

<a id="sym-1876235"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 445 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::clear()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876381)

<a id="sym-1876236"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 448 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::empty() const
```

AST · строки 448–448

```
448 Возвращает mTable.size() == numBackgroundTiles()
```

<a id="sym-1876237"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 453 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::expand(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876370)

Комментарий исходника

```
@brief Expand this node's table so that (x, y, z) is included in the index range.
@return @c true if an expansion was performed (i.e., if (x, y, z) was not already
included in the index range).
```

<a id="sym-1876238"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 455 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getLevel()
```

AST · строки 455–455

```
455 Возвращает LEVEL
```

<a id="sym-1876239"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getNodeLog2Dims

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 456 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getNodeLog2Dims(std::vector<Index> & dims)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876371)

<a id="sym-1876240"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getChildDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 457 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getChildDim()
```

AST · строки 457–457

```
457 Возвращает ChildType::DIM
```

<a id="sym-1876241"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getTableSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 460 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getTableSize() const
```

AST · строки 460–460

```
460 Возвращает static_cast<Index>(mTable.size())
```

<a id="sym-1876242"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getWidth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 462 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getWidth() const
```

AST · строки 462–462

```
462 Возвращает this->getMaxIndex()[0] - this->getMinIndex()[0]
```

<a id="sym-1876243"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getHeight

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 463 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getHeight() const
```

AST · строки 463–463

```
463 Возвращает this->getMaxIndex()[1] - this->getMinIndex()[1]
```

<a id="sym-1876244"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 464 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getDepth() const
```

AST · строки 464–464

```
464 Возвращает this->getMaxIndex()[2] - this->getMinIndex()[2]
```

<a id="sym-1876245"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getMinIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 467 · prototype

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getMinIndex() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876372)

Комментарий исходника

```
Return the smallest index of the current tree.
```

<a id="sym-1876246"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getMaxIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 469 · prototype

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getMaxIndex() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876373)

Комментарий исходника

```
Return the largest index of the current tree.
```

<a id="sym-1876247"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getIndexRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 471 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getIndexRange(CoordBBox & bbox) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876374)

Комментарий исходника

```
Return the current index range.  Both min and max are inclusive.
```

<a id="sym-1876248"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasSameTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 476 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasSameTopology(const RootNode<OtherChildType> & other) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876375)

Комментарий исходника

```
@brief Return @c true if the given tree has the same node and active value
topology as this tree (but possibly a different @c ValueType).
```

<a id="sym-1876249"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasSameConfiguration

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 480 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasSameConfiguration(const RootNode<OtherChildType> & other)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876376)

Комментарий исходника

```
Return @c false if the other node's dimensions don't match this node's.
```

<a id="sym-1876250"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasCompatibleValueType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 485 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasCompatibleValueType(const RootNode<OtherChildType> & other)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876378)

Комментарий исходника

```
Return @c true if values of the other node's ValueType can be converted
to values of this node's ValueType.
```

<a id="sym-1876251"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::leafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 487 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::leafCount() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876383)

<a id="sym-1876252"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::nonLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 488 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::nonLeafCount() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876384)

<a id="sym-1876253"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::childCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 489 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::childCount() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876385)

<a id="sym-1876254"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::tileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 490 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::tileCount() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876386)

<a id="sym-1876255"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::activeTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 491 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::activeTileCount() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876387)

<a id="sym-1876256"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::inactiveTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 492 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::inactiveTileCount() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876388)

<a id="sym-1876257"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::onVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 493 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::onVoxelCount() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876389)

<a id="sym-1876258"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::offVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 494 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::offVoxelCount() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876390)

<a id="sym-1876259"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::onLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 495 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::onLeafVoxelCount() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876391)

<a id="sym-1876260"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::offLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 496 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::offLeafVoxelCount() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876392)

<a id="sym-1876261"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::onTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 497 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::onTileCount() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876393)

<a id="sym-1876262"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 498 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::nodeCount(std::vector<Index64> & vec) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876394)

<a id="sym-1876263"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 500 · prototype

```
OPENVDB_DEPRECATED_MESSAGE ("Use input type std::vector<Index64> for nodeCount.")void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::nodeCount(std::vector<Index32> & vec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1876264"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 502 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isValueOn(const Coord & xyz) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876396)

<a id="sym-1876265"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 505 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasActiveTiles() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876397)

Комментарий исходника

```
Return @c true if this root node, or any of its child nodes, have active tiles.
```

<a id="sym-1876266"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 507 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValue(const Coord & xyz) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1876267"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 508 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeValue(const Coord & xyz,ValueType & value) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876416)

<a id="sym-1876268"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValueDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 513 · prototype

```
int openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValueDepth(const Coord & xyz) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876401)

Комментарий исходника

```
@brief Return the tree depth (0 = root) at which the value of voxel (x, y, z) resides.
@details If (x, y, z) isn't explicitly represented in the tree (i.e.,
it is implicitly a background voxel), return -1.
```

<a id="sym-1876269"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 516 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setActiveState(const Coord & xyz,bool on)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876404)

Комментарий исходника

```
Set the active state of the voxel at the given coordinates but don't change its value.
```

<a id="sym-1876270"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 518 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOnly(const Coord & xyz,const ValueType & value)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876410)

Комментарий исходника

```
Set the value of the voxel at the given coordinates but don't change its active state.
```

<a id="sym-1876271"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 520 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOn(const Coord & xyz,const ValueType & value)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876408)

Комментарий исходника

```
Set the value of the voxel at the given coordinates and mark the voxel as active.
```

<a id="sym-1876272"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 522 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOff(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876403)

Комментарий исходника

```
Mark the voxel at the given coordinates as inactive but don't change its value.
```

<a id="sym-1876273"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 524 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOff(const Coord & xyz,const ValueType & value)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876406)

Комментарий исходника

```
Set the value of the voxel at the given coordinates and mark the voxel as inactive.
```

<a id="sym-1876274"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 529 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValue(const Coord & xyz,const ModifyOp & op)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876412)

Комментарий исходника

```
@brief Apply a functor to the value of the voxel at the given coordinates
and mark the voxel as active.
```

<a id="sym-1876275"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValueAndActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 532 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValueAndActiveState(const Coord & xyz,const ModifyOp & op)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876414)

Комментарий исходника

```
Apply a functor to the voxel at the given coordinates.
```

<a id="sym-1876276"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 543 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::fill(const CoordBBox & bbox,const ValueType & value,bool active=true)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876418)

Комментарий исходника

```
@{
@brief Set all voxels within a given axis-aligned box to a constant value.
@param bbox    inclusive coordinates of opposite corners of an axis-aligned box
@param value   the value to which to set voxels within the box
@param active  if true, mark voxels within the box as active,
otherwise mark them as inactive
@note This operation generates a sparse, but not always optimally sparse,
representation of the filled box. Follow fill operations with a prune()
operation for optimal sparseness.
```

<a id="sym-1876277"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::sparseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 544 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::sparseFill(const CoordBBox & bbox,const ValueType & value,bool active=true)
```

Передаёт управление this->fill с аргументами bbox, value, active. Сам вызов записан как отдельная инструкция.

AST · строки 544–547

```
546 Вызывает this->fill(bbox, value, active)
```

<a id="sym-1876278"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::denseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 557 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::denseFill(const CoordBBox & bbox,const ValueType & value,bool active=true)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876419)

Комментарий исходника

```
@brief Set all voxels within a given axis-aligned box to a constant value
and ensure that those voxels are all represented at the leaf level.
@param bbox    inclusive coordinates of opposite corners of an axis-aligned box.
@param value   the value to which to set voxels within the box.
@param active  if true, mark voxels within the box as active,
otherwise mark them as inactive.
@sa voxelizeActiveTiles()
```

<a id="sym-1876279"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::voxelizeActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 567 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::voxelizeActiveTiles(bool threaded=true)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876420)

Комментарий исходника

```
@brief Densify active tiles, i.e., replace them with leaf-level active voxels.

@param threaded if true, this operation is multi-threaded (over the internal nodes).

@warning This method can explode the tree's memory footprint, especially if it
contains active tiles at the upper levels (in particular the root level)!

@sa denseFill()
```

<a id="sym-1876280"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::copyToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 575 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::copyToDense(const CoordBBox & bbox,DenseT & dense) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876421)

Комментарий исходника

```
@brief Copy into a dense grid the values of all voxels, both active and inactive,
that intersect a given bounding box.
@param bbox   inclusive bounding box of the voxels to be copied into the dense grid
@param dense  dense grid with a stride in @e z of one (see tools::Dense
in tools/Dense.h for the required API)
```

<a id="sym-1876281"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 581 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::writeTopology(std::ostream &,bool toHalf=false) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876422)

Комментарий исходника

```

I/O
```

<a id="sym-1876282"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 582 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::readTopology(std::istream &,bool fromHalf=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876423)

<a id="sym-1876283"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 584 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::writeBuffers(std::ostream &,bool toHalf=false) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876424)

<a id="sym-1876284"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 585 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::readBuffers(std::istream &,bool fromHalf=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876425)

<a id="sym-1876285"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 586 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::readBuffers(std::istream &,const CoordBBox &,bool fromHalf=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876426)

<a id="sym-1876286"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 597 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValueAndCache(const Coord & xyz,AccessorT &) const
```

Комментарий исходника

```

Voxel access

Return the value of the voxel at the given coordinates and, if necessary, update
the accessor with pointers to the nodes along the path from the root node to
the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1876287"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isValueOnAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 603 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isValueOnAndCache(const Coord & xyz,AccessorT &) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876398)

Комментарий исходника

```
Return @c true if the voxel at the given coordinates is active and, if necessary,
update the accessor with pointers to the nodes along the path from the root node
to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1876288"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 610 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueAndCache(const Coord & xyz,const ValueType & value,AccessorT &)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876409)

Комментарий исходника

```
Change the value of the voxel at the given coordinates and mark it as active.
If necessary, update the accessor with pointers to the nodes along the path
from the root node to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1876289"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOnlyAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 617 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOnlyAndCache(const Coord & xyz,const ValueType & value,AccessorT &)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876411)

Комментарий исходника

```
Set the value of the voxel at the given coordinates without changing its active state.
If necessary, update the accessor with pointers to the nodes along the path
from the root node to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1876290"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 625 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValueAndCache(const Coord & xyz,const ModifyOp & op,AccessorT &)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876413)

Комментарий исходника

```
Apply a functor to the value of the voxel at the given coordinates
and mark the voxel as active.
If necessary, update the accessor with pointers to the nodes along the path
from the root node to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1876291"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValueAndActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 632 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValueAndActiveStateAndCache(const Coord & xyz,const ModifyOp & op,AccessorT &)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876415)

Комментарий исходника

```
Apply a functor to the voxel at the given coordinates.
If necessary, update the accessor with pointers to the nodes along the path
from the root node to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1876292"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOffAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 639 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOffAndCache(const Coord & xyz,const ValueType & value,AccessorT &)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876407)

Комментарий исходника

```
Change the value of the voxel at the given coordinates and mark it as inactive.
If necessary, update the accessor with pointers to the nodes along the path
from the root node to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1876293"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 646 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setActiveStateAndCache(const Coord & xyz,bool on,AccessorT &)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876405)

Комментарий исходника

```
Set the active state of the voxel at the given coordinates without changing its value.
If necessary, update the accessor with pointers to the nodes along the path
from the root node to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1876294"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 654 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeValueAndCache(const Coord & xyz,ValueType & value,AccessorT &) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876417)

Комментарий исходника

```
Return, in @a value, the value of the voxel at the given coordinates and,
if necessary, update the accessor with pointers to the nodes along
the path from the root node to the node containing the voxel.
@return @c true if the voxel at the given coordinates is active
@note Used internally by ValueAccessor.
```

<a id="sym-1876295"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValueDepthAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 662 · prototype

```
int openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValueDepthAndCache(const Coord & xyz,AccessorT &) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876402)

Комментарий исходника

```
Return the tree depth (0 = root) at which the value of voxel (x, y, z) resides.
If (x, y, z) isn't explicitly represented in the tree (i.e., it is implicitly
a background voxel), return -1. If necessary, update the accessor with pointers
to the nodes along the path from the root node to the node containing the voxel.
@note Used internally by ValueAccessor.
```

<a id="sym-1876296"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 665 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::clip(const CoordBBox &)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876427)

Комментарий исходника

```
Set all voxels that lie outside the given axis-aligned box to the background.
```

<a id="sym-1876297"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::prune

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 672 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::prune(const ValueType & tolerance=zeroVal<ValueType> ())
```

[Разбор связанной реализации](symbols-1877.md#sym-1876428)

Комментарий исходника

```
@brief Reduce the memory footprint of this tree by replacing with tiles
any nodes whose values are all the same (optionally to within a tolerance)
and have the same active state.

@note Consider instead using tools::prune which is multi-threaded!
```

<a id="sym-1876298"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 676 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addLeaf(LeafNodeType * leaf)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876430)

Комментарий исходника

```
@brief Add the given leaf node to this tree, creating a new branch if necessary.
If a leaf node with the same origin already exists, replace it.
```

<a id="sym-1876299"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 681 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addLeafAndCache(LeafNodeType * leaf,AccessorT &)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876431)

Комментарий исходника

```
@brief Same as addLeaf() but, if necessary, update the given accessor with pointers
to the nodes along the path from the root node to the node containing the coordinate.
```

<a id="sym-1876300"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::stealNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 692 · prototype

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::stealNode(const Coord & xyz,const ValueType & value,bool state)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876429)

Комментарий исходника

```
@brief Return a pointer to the node of type @c NodeT that contains voxel (x, y, z)
and replace it with a tile of the specified value and state.
If no such node exists, leave the tree unchanged and return @c nullptr.

@note The caller takes ownership of the node and is responsible for deleting it.

@warning Since this method potentially removes nodes and branches of the tree,
it is important to clear the caches of all ValueAccessors associated with this tree.
```

<a id="sym-1876301"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 699 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addChild(ChildType * child)
```

Комментарий исходника

```
@brief Add the given child node at the root level.
If a child node with the same origin already exists, delete the old node and add
the new node in its place (i.e. ownership of the new child node is transferred
to this RootNode).
@return @c true (for consistency with InternalNode::addChild)
```

<a id="sym-1876302"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 703 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addTile(const Coord & xyz,const ValueType & value,bool state)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876434)

Комментарий исходника

```
@brief Add a tile containing voxel (x, y, z) at the root level,
deleting the existing branch if necessary.
```

<a id="sym-1876303"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 708 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addTile(Index level,const Coord & xyz,const ValueType & value,bool state)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876435)

Комментарий исходника

```
@brief Add a tile containing voxel (x, y, z) at the specified tree level,
creating a new branch if necessary.  Delete any existing lower-level nodes
that contain (x, y, z).
```

<a id="sym-1876304"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addTileAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 713 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addTileAndCache(Index level,const Coord & xyz,const ValueType &,bool state,AccessorT &)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876436)

Комментарий исходника

```
@brief Same as addTile() but, if necessary, update the given accessor with pointers
to the nodes along the path from the root node to the node containing the coordinate.
```

<a id="sym-1876305"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::deleteChildOrTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 719 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::deleteChildOrTile(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876437)

Комментарий исходника

```
@brief Delete any child or tile containing voxel (x, y, z) at the root level.
Do nothing if no child or tile was found.
@warning This method will invalidate any existing RootNode iterators.
@return @c true if child or tile was deleted
```

<a id="sym-1876306"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::touchLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 726 · prototype

```
LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::touchLeaf(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876438)

Комментарий исходника

```
@brief Return a pointer to the leaf node that contains voxel (x, y, z).
If no such node exists, create one that preserves the values and
active states of all voxels.
@details Use this method to preallocate a static tree topology
over which to safely perform multithreaded processing.
```

<a id="sym-1876307"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::touchLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 731 · prototype

```
LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::touchLeafAndCache(const Coord & xyz,AccessorT & acc)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876439)

Комментарий исходника

```
@brief Same as touchLeaf() but, if necessary, update the given accessor with pointers
to the nodes along the path from the root node to the node containing the coordinate.
```

<a id="sym-1876308"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 737 · prototype

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeNode(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876440)

Комментарий исходника

```
@{
@brief Return a pointer to the node that contains voxel (x, y, z).
If no such node exists, return @c nullptr.
```

<a id="sym-1876309"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 739 · prototype

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeNode(const Coord & xyz) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876441)

<a id="sym-1876310"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 741 · prototype

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstNode(const Coord & xyz) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876442)

<a id="sym-1876311"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 748 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probe(const Coord & xyz,ChildNodeType * & child,ValueType & value,bool & active)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876443)

Комментарий исходника

```
@{
@brief Return a pointer to the root child node that contains voxel (x, y, z).
If no such node exists, query and set the tile value and active status and
return @c nullptr.
```

<a id="sym-1876312"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConst

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 749 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConst(const Coord & xyz,const ChildNodeType * & child,ValueType & value,bool & active) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876444)

<a id="sym-1876313"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 750 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probe(const Coord & xyz,const ChildNodeType * & child,ValueType & value,bool & active) const
```

Возвращает результат this->probeConst с аргументами xyz, child, value, active. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–750

```
750 Возвращает this->probeConst(xyz, child, value, active)
```

<a id="sym-1876314"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 757 · prototype

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeNodeAndCache(const Coord & xyz,AccessorT & acc)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876452)

Комментарий исходника

```
@{
@brief Same as probeNode() but, if necessary, update the given accessor with pointers
to the nodes along the path from the root node to the node containing the coordinate.
```

<a id="sym-1876315"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 759 · prototype

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstNodeAndCache(const Coord & xyz,AccessorT & acc) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876453)

<a id="sym-1876316"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 765 · prototype

```
ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeChild(const Coord & xyz)
```

Комментарий исходника

```
@{
@brief Return a pointer to the root child node that contains voxel (x, y, z).
If no such node exists, return @c nullptr.
```

<a id="sym-1876317"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 766 · prototype

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstChild(const Coord & xyz) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 767](symbols-1877.md#sym-1876318)

<a id="sym-1876318"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 767 · function

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeChild(const Coord & xyz) const
```

Возвращает результат this->probeConstChild с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–767

```
767 Возвращает this->probeConstChild(xyz)
```

<a id="sym-1876319"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 773 · prototype

```
LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeLeaf(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876447)

Комментарий исходника

```
@{
@brief Return a pointer to the leaf node that contains voxel (x, y, z).
If no such node exists, return @c nullptr.
```

<a id="sym-1876320"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 774 · prototype

```
const LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstLeaf(const Coord & xyz) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 775](symbols-1877.md#sym-1876321)

<a id="sym-1876321"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 775 · function

```
const LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeLeaf(const Coord & xyz) const
```

Возвращает результат this->probeConstLeaf с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–775

```
775 Возвращает this->probeConstLeaf(xyz)
```

<a id="sym-1876322"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 782 · prototype

```
LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeLeafAndCache(const Coord & xyz,AccessorT & acc)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876449)

Комментарий исходника

```
@{
@brief Same as probeLeaf() but, if necessary, update the given accessor with pointers
to the nodes along the path from the root node to the node containing the coordinate.
```

<a id="sym-1876323"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 784 · prototype

```
const LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstLeafAndCache(const Coord & xyz,AccessorT & acc) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2943](symbols-1877.md#sym-1876451)

<a id="sym-1876324"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 786 · prototype

```
const LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeLeafAndCache(const Coord & xyz,AccessorT & acc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1876325"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getTileValueUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 800 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getTileValueUnsafe(const Coord & xyz) const
```

Комментарий исходника

```
@brief Return the tile value at the given coordinate.
@note Use cbeginValueAll() for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1876326"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getTileValueUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 804 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getTileValueUnsafe(const Coord & xyz,ValueType & value) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876455)

Комментарий исходника

```
@brief Return the tile value and active state at the given coordinate.
@note Use cbeginValueAll() for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1876327"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 808 · prototype

```
ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getChildUnsafe(const Coord & xyz)
```

Комментарий исходника

```
@brief Return the child node at the given coordinate.
@note Use beginChildAll() for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1876328"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getConstChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 812 · prototype

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getConstChildUnsafe(const Coord & xyz) const
```

Комментарий исходника

```
@brief Return the child node at the given coordinate.
@note Use cbeginChildAll() for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1876329"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 816 · prototype

```
const ChildNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getChildUnsafe(const Coord & xyz) const
```

Комментарий исходника

```
@brief Return the child node at the given coordinate.
@note Use cbeginChildAll() for a safer alternative.
@warning This method should only be used by experts seeking low-level optimizations.
```

<a id="sym-1876330"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 846 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getNodes(ArrayT & array)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876459)

Комментарий исходника

```
@{
@brief Adds all nodes of a certain type to a container with the following API:
@code
struct ArrayT {
using value_type = ...;// defines the type of nodes to be added to the array
void push_back(value_type nodePtr);// method that add nodes to the array
};
@endcode
@details An example of a wrapper around a c-style array is:
@code
struct MyArray {
using value_type = LeafType*;
value_type* ptr;
MyArray(value_type* array) : ptr(array) {}
void push_back(value_type leaf) { *ptr++ = leaf; }
};
@endcode
@details An example that constructs a list of pointer to all leaf nodes is:
@code
std::vector<const LeafNodeType*> array;//most std contains have the required API
array.reserve(tree.leafCount());//this is a fast preallocation.
tree.getNodes(array);
@endcode
```

<a id="sym-1876331"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 847 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getNodes(ArrayT & array) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876460)

Комментарий исходника

```
@{
@brief Adds all nodes of a certain type to a container with the following API:
@code
struct ArrayT {
using value_type = ...;// defines the type of nodes to be added to the array
void push_back(value_type nodePtr);// method that add nodes to the array
};
@endcode
@details An example of a wrapper around a c-style array is:
@code
struct MyArray {
using value_type = LeafType*;
value_type* ptr;
MyArray(value_type* array) : ptr(array) {}
void push_back(value_type leaf) { *ptr++ = leaf; }
};
@endcode
@details An example that constructs a list of pointer to all leaf nodes is:
@code
std::vector<const LeafNodeType*> array;//most std contains have the required API
array.reserve(tree.leafCount());//this is a fast preallocation.
tree.getNodes(array);
@endcode
```

<a id="sym-1876332"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::stealNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 875 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::stealNodes(ArrayT & array,const ValueType & value,bool state)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876461)

Комментарий исходника

```
@{
@brief Steals all nodes of a certain type from the tree and
adds them to a container with the following API:
@code
struct ArrayT {
using value_type = ...;// defines the type of nodes to be added to the array
void push_back(value_type nodePtr);// method that add nodes to the array
};
@endcode
@details An example of a wrapper around a c-style array is:
@code
struct MyArray {
using value_type = LeafType*;
value_type* ptr;
MyArray(value_type* array) : ptr(array) {}
void push_back(value_type leaf) { *ptr++ = leaf; }
};
@endcode
@details An example that constructs a list of pointer to all leaf nodes is:
@code
std::vector<const LeafNodeType*> array;//most std contains have the required API
array.reserve(tree.leafCount());//this is a fast preallocation.
tree.stealNodes(array);
@endcode
```

<a id="sym-1876333"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::stealNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 877 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::stealNodes(ArrayT & array)
```

Передаёт управление this->stealNodes с аргументами array, mBackground, false. Сам вызов записан как отдельная инструкция.

AST · строки 877–877

```
877 Вызывает this->stealNodes(array, mBackground, false)
```

<a id="sym-1876334"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 887 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::merge(RootNode & other)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876462)

Комментарий исходника

```
@brief Efficiently merge another tree into this tree using one of several schemes.
@details This operation is primarily intended to combine trees that are mostly
non-overlapping (for example, intermediate trees from computations that are
parallelized across disjoint regions of space).
@note This operation is not guaranteed to produce an optimally sparse tree.
Follow merge() with prune() for optimal sparseness.
@warning This operation always empties the other tree.
```

<a id="sym-1876335"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::topologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 906 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::topologyUnion(const RootNode<OtherChildType> & other,const bool preserveTiles=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876463)

Комментарий исходника

```
@brief Union this tree's set of active values with the active values
of the other tree, whose @c ValueType may be different.
@details The resulting state of a value is active if the corresponding value
was already active OR if it is active in the other tree.  Also, a resulting
value maps to a voxel if the corresponding value already mapped to a voxel
OR if it is a voxel in the other tree.  Thus, a resulting value can only
map to a tile if the corresponding value already mapped to a tile
AND if it is a tile value in other tree.

@note This operation modifies only active states, not values.
Specifically, active tiles and voxels in this tree are not changed, and
tiles or voxels that were inactive in this tree but active in the other tree
are marked as active in this tree but left with their original values.

@note If preserveTiles is true, any active tile in this topology
will not be densified by overlapping child topology.
```

<a id="sym-1876336"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::topologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 922 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::topologyIntersection(const RootNode<OtherChildType> & other)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876464)

Комментарий исходника

```
@brief Intersects this tree's set of active values with the active values
of the other tree, whose @c ValueType may be different.
@details The resulting state of a value is active only if the corresponding
value was already active AND if it is active in the other tree. Also, a
resulting value maps to a voxel if the corresponding value
already mapped to an active voxel in either of the two grids
and it maps to an active tile or voxel in the other grid.

@note This operation can delete branches in this grid if they
overlap with inactive tiles in the other grid. Likewise active
voxels can be turned into inactive voxels resulting in leaf
nodes with no active values. Thus, it is recommended to
subsequently call prune.
```

<a id="sym-1876337"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::topologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 935 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::topologyDifference(const RootNode<OtherChildType> & other)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876465)

Комментарий исходника

```
@brief Difference this tree's set of active values with the active values
of the other tree, whose @c ValueType may be different. So a
resulting voxel will be active only if the original voxel is
active in this tree and inactive in the other tree.

@note This operation can delete branches in this grid if they
overlap with active tiles in the other grid. Likewise active
voxels can be turned into inactive voxels resulting in leaf
nodes with no active values. Thus, it is recommended to
subsequently call prune.
```

<a id="sym-1876338"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 938 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::combine(RootNode & other,CombineOp &,bool prune=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876466)

<a id="sym-1876339"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 941 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::combine2(const RootNode & other0,const OtherRootNode & other1,CombineOp & op,bool prune=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876469)

<a id="sym-1876340"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::origin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 945 · function

```
const Coord & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::origin() const
```

Границы Ctags · строки 945–945

```
945 Возвращает mOrigin
```

<a id="sym-1876341"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 951 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setOrigin(const Coord & origin)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876433)

Комментарий исходника

```
@brief change the origin on this root node
@param origin the index coordinates of the new alignment

@warning This method will throw if the origin is non-zero, since
other tools do not yet support variable offsets.
```

<a id="sym-1876342"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::coordToKey

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 954 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::RootNode::coordToKey(const Coord & xyz) const
```

AST · строки 954–954

```
954 Возвращает (xyz - mOrigin) & ~(ChildType::DIM - 1)
```

<a id="sym-1876343"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasKey

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 957 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasKey(const Coord & key) const
```

AST · строки 957–957

```
957 Возвращает mTable.find(key) != mTable.end()
```

<a id="sym-1876344"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::insertKeys

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 968 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::insertKeys(CoordSet &) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876368)

Комментарий исходника

```
Insert this node's mTable keys into the given set.
```

<a id="sym-1876345"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::findKey

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 973 · function

```
MapIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::findKey(const Coord & key)
```

Возвращает результат mTable.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 973–973

```
973 Возвращает mTable.find(key)
```

<a id="sym-1876346"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::findKey

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 974 · function

```
MapCIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::findKey(const Coord & key) const
```

Возвращает результат mTable.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–974

```
974 Возвращает mTable.find(key)
```

<a id="sym-1876347"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::findCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 979 · function

```
MapIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::findCoord(const Coord & xyz)
```

AST · строки 979–979

```
979 Возвращает mTable.find(coordToKey(xyz))
```

<a id="sym-1876348"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::findCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 980 · function

```
MapCIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::findCoord(const Coord & xyz) const
```

AST · строки 980–980

```
980 Возвращает mTable.find(coordToKey(xyz))
```

<a id="sym-1876349"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::findOrAddCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 985 · prototype

```
MapIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::findOrAddCoord(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876369)

Комментарий исходника

```
@}
@brief Convert the given coordinates to a key and look the key up in this node's mTable.
@details If the key is not found, insert a background tile with that key.
@return an iterator pointing to the matching mTable entry.
```

<a id="sym-1876350"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::enforceSameConfiguration

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 992 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::enforceSameConfiguration(const RootNode<OtherChildType> & other)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876377)

Комментарий исходника

```
@brief Verify that the tree rooted at @a other has the same configuration
(levels, branching factors and node dimensions) as this tree, but allow
their ValueTypes to differ.
@throw TypeError if the other tree's configuration doesn't match this tree's.
```

<a id="sym-1876351"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::enforceCompatibleValueTypes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1000 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::enforceCompatibleValueTypes(const RootNode<OtherChildType> & other)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876379)

Комментарий исходника

```
@brief Verify that @a other has values of a type that can be converted
to this node's ValueType.
@details For example, values of type float are compatible with values of type Vec3s,
because a Vec3s can be constructed from a float.  But the reverse is not true.
@throw TypeError if the other node's ValueType is not convertible into this node's.
```

<a id="sym-1876352"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::doCombine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1003 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::doCombine2(const RootNode &,const OtherRootNode &,CombineOp &,bool prune)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876470)

<a id="sym-1876353"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1072 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode()
```

AST · строки 1072–1076

```
1073 Инициализирует — : mBackground(zeroVal<ValueType>()) , mOrigin(0, 0, 0)
1075 Пустое тело функции.
```

<a id="sym-1876354"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1081 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode(const ValueType & background)
```

AST · строки 1081–1085

```
1082 Инициализирует — : mBackground(background) , mOrigin(0, 0, 0)
1084 Пустое тело функции.
```

<a id="sym-1876355"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1091 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode(const RootNode<OtherChildType> & other,const ValueType & backgd,const ValueType & foregd,TopologyCopy)
```

AST · строки 1091–1112

```
1093 Инициализирует — : mBackground(backgd) , mOrigin(other.mOrigin) , mTransientData(other.mTransientData)
1097 Операция — using OtherRootT = RootNode<OtherChildType>;
1099 Если (mOrigin != Coord(0,0,0))
1100   Вызывает OPENVDB_THROW(ValueError, "RootNode::RootNode: non-zero offsets are currently not supported")
1103 Вызывает enforceSameConfiguration(other)
1105 Объявляет — const Tile bgTile(backgd, /*active=*/false), fgTile(foregd, true);
1107 Цикл — for (typename OtherRootT::MapCIter i=other.mTable.begin(), e=other.mTable.end(); i != e; ++i)
1108   Вызывает mTable.emplace(i->first, OtherRootT::isTile(i) ? NodeStruct(OtherRootT::isTileOn(i) ? fgTile : bgTile) : NodeStruct(*(new ChildT(OtherRootT::getChild(i), backgd, foregd, TopologyCopy()))))
```

<a id="sym-1876356"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1118 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::RootNode::RootNode(const RootNode<OtherChildType> & other,const ValueType & backgd,TopologyCopy)
```

AST · строки 1118–1140

```
1120 Инициализирует — : mBackground(backgd) , mOrigin(other.mOrigin) , mTransientData(other.mTransientData)
1124 Операция — using OtherRootT = RootNode<OtherChildType>;
1126 Если (mOrigin != Coord(0,0,0))
1127   Вызывает OPENVDB_THROW(ValueError, "RootNode::RootNode: non-zero offsets are currently not supported")
1130 Вызывает enforceSameConfiguration(other)
1132 Объявляет — const Tile bgTile(backgd, /*active=*/false), fgTile(backgd, true);
1134 Цикл — for (typename OtherRootT::MapCIter i=other.mTable.begin(), e=other.mTable.end(); i != e; ++i)
1135   Вызывает mTable.emplace(i->first, OtherRootT::isTile(i) ? NodeStruct(OtherRootT::isTileOn(i) ? fgTile : bgTile) : NodeStruct(*(new ChildT(OtherRootT::getChild(i), backgd, TopologyCopy()))))
```

<a id="sym-1876357"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNodeCopyHelper::copyWithValueConversion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1152 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNodeCopyHelper::copyWithValueConversion(RootT & self,const OtherRootT & other)
```

AST · строки 1152–1166

```
1156 Вызывает self.enforceSameConfiguration(other)
1157 Вызывает self.enforceCompatibleValueTypes(other)
1159 Объявляет — std::ostringstream ostr;
1163 Операция — ostr << "cannot convert a " << typeNameAsString<OtherRootT>() << " to a " << typeNameAsString<RootT>()
1165 Вызывает OPENVDB_THROW(TypeError, ostr.str())
```

<a id="sym-1876358"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNodeCopyHelper::copyWithValueConversion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1173 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNodeCopyHelper::copyWithValueConversion(RootT & self,const OtherRootT & other)
```

AST · строки 1173–1207

```
1175 Операция — using ValueT = typename RootT::ValueType;
1176 Операция — using ChildT = typename RootT::ChildNodeType;
1177 Операция — using Tile = typename RootT::Tile;
1178 Операция — using OtherValueT = typename OtherRootT::ValueType;
1179 Операция — using OtherMapCIter = typename OtherRootT::MapCIter;
1180 Операция — using OtherTile = typename OtherRootT::Tile;
1182 Операция — struct Local { /// @todo Consider using a value conversion functor passed as an argument instead. static inline ValueT convertValue(const OtherValueT& val) { return ValueT(val); } }
1187 Записывает в self.mBackground значение Local::convertValue(other.mBackground)
1188 Если (other.mOrigin != Coord(0,0,0))
1189   Вызывает OPENVDB_THROW(ValueError, "RootNodeCopyHelper::copyWithValueConversion: non-zero offsets are currently not supported")
1191 Записывает в self.mOrigin значение other.mOrigin
1192 Записывает в self.mTransientData значение other.mTransientData
1194 Вызывает self.clear()
1196 Цикл — for (OtherMapCIter i = other.mTable.begin(), e = other.mTable.end(); i != e; ++i)
1197   Если (other.isTile(i))
1199     Объявляет — const OtherTile& otherTile = other.getTile(i);
1200     Вызывает self.mTable.emplace(i->first, Tile(Local::convertValue(otherTile.value), otherTile.active))
1202   Иначе
1204     Вызывает self.mTable.emplace(i->first, *(new ChildT(other.getChild(i))))
```

<a id="sym-1876359"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNodeCopyHelper::copyWithValueConversion::Local::convertValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1184 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tree::RootNodeCopyHelper::copyWithValueConversion::Local::convertValue(const OtherValueT & val)
```

Возвращает результат ValueT с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1184–1184

```
1184 Возвращает ValueT(val)
```

<a id="sym-1876360"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1214 · function

```
RootNode<ChildT> & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::operator =(const RootNode & other)
```

AST · строки 1214–1232

```
1216 Если (&other != this)
1217   Записывает в mBackground значение other.mBackground
1218   Записывает в mOrigin значение other.mOrigin
1219   Если (mOrigin != Coord(0,0,0))
1220     Вызывает OPENVDB_THROW(ValueError, "RootNode::operator=: non-zero offsets are currently not supported")
1222   Записывает в mTransientData значение other.mTransientData
1224   Вызывает this->clear()
1226   Цикл — for (MapCIter i = other.mTable.begin(), e = other.mTable.end(); i != e; ++i)
1227     Вызывает mTable.emplace(i->first, isTile(i) ? NodeStruct(getTile(i)) : NodeStruct(*(new ChildT(getChild(i)))))
1231 Возвращает *this
```

<a id="sym-1876361"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1238 · function

```
RootNode<ChildT> & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::operator =(const RootNode<OtherChildType> & other)
```

AST · строки 1238–1246

```
1240 Операция — using OtherRootT = RootNode<OtherChildType>;
1241 Операция — using OtherValueT = typename OtherRootT::ValueType;
1242 Объявляет — static const bool compatible = (SameConfiguration<OtherRootT>::value && CanConvertType</*from=*/OtherValueT, /*to=*/ValueType>::value);
1244 Вызывает RootNodeCopyHelper<RootNode, OtherRootT, compatible>::copyWithValueConversion(*this, other)
1245 Возвращает *this
```

<a id="sym-1876362"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1253 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setBackground(const ValueType & background,bool updateChildNodes)
```

AST · строки 1253–1276

```
1255 Если (math::isExactlyEqual(background, mBackground))
1255   Завершает вызов без значения
1257 Если (updateChildNodes)
1260   Цикл — for (MapIter iter=mTable.begin(); iter!=mTable.end(); ++iter)
1261     Объявляет — ChildT *child = iter->second.child;
1262     Если (child)
1263       Вызывает child->resetBackground(/*old=*/mBackground, /*new=*/background)
1264     Иначе
1265       Объявляет — Tile& tile = getTile(iter);
1266       Если (tile.active)
1266         Переходит к следующей итерации — continue;
1267       Если (math::isApproxEqual(tile.value, mBackground))
1268         Записывает в tile.value значение background
1269       Иначе
1269         Если (math::isApproxEqual(tile.value, math::negative(mBackground)))
1270           Записывает в tile.value значение math::negative(background)
1275 Записывает в mBackground значение background
```

<a id="sym-1876363"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isBackgroundTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1280 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isBackgroundTile(const Tile & tile) const
```

AST · строки 1280–1283

```
1282 Возвращает !tile.active && math::isApproxEqual(tile.value, mBackground)
```

<a id="sym-1876364"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isBackgroundTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1287 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isBackgroundTile(const MapIter & iter) const
```

AST · строки 1287–1290

```
1289 Возвращает isTileOff(iter) && math::isApproxEqual(getTile(iter).value, mBackground)
```

<a id="sym-1876365"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isBackgroundTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1294 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isBackgroundTile(const MapCIter & iter) const
```

AST · строки 1294–1297

```
1296 Возвращает isTileOff(iter) && math::isApproxEqual(getTile(iter).value, mBackground)
```

<a id="sym-1876366"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::numBackgroundTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1302 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::RootNode::numBackgroundTiles() const
```

AST · строки 1302–1309

```
1304 Объявляет — size_t count = 0;
1305 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1306   Если (this->isBackgroundTile(i))
1306     Операция — ++count
1308 Возвращает count
```

<a id="sym-1876367"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::eraseBackgroundTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1314 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::RootNode::eraseBackgroundTiles()
```

AST · строки 1314–1324

```
1316 Объявляет — std::set<Coord> keysToErase;
1317 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1318   Если (this->isBackgroundTile(i))
1318     Вызывает keysToErase.insert(i->first)
1320 Цикл — for (std::set<Coord>::iterator i = keysToErase.begin(), e = keysToErase.end(); i != e; ++i)
1321   Вызывает mTable.erase(*i)
1323 Возвращает keysToErase.size()
```

<a id="sym-1876368"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::insertKeys

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1332 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::insertKeys(CoordSet & keys) const
```

AST · строки 1332–1337

```
1334 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1335   Вызывает keys.insert(i->first)
```

<a id="sym-1876369"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::findOrAddCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1342 · function

```
RootNode<ChildT>::MapIter openvdb::OPENVDB_VERSION_NAME::tree::RootNode::findOrAddCoord(const Coord & xyz)
```

AST · строки 1342–1348

```
1344 Объявляет — const Coord key = coordToKey(xyz);
1345 Объявляет — std::pair<MapIter, bool> result = mTable.try_emplace(key, Tile(mBackground, /*active=*/false));
1347 Возвращает result.first
```

<a id="sym-1876370"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1353 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::expand(const Coord & xyz)
```

AST · строки 1353–1359

```
1355 Объявляет — const Coord key = coordToKey(xyz);
1356 Объявляет — std::pair<MapIter, bool> result = mTable.try_emplace(key, Tile(mBackground, /*active=*/false));
1358 Возвращает result.second
```

<a id="sym-1876371"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getNodeLog2Dims

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1367 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getNodeLog2Dims(std::vector<Index> & dims)
```

AST · строки 1367–1371

```
1369 Вызывает dims.push_back(0)
1370 Вызывает ChildT::getNodeLog2Dims(dims)
```

<a id="sym-1876372"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getMinIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1376 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getMinIndex() const
```

AST · строки 1376–1379

```
1378 Возвращает mTable.empty() ? Coord(0) : mTable.begin()->first
```

<a id="sym-1876373"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getMaxIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1383 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getMaxIndex() const
```

AST · строки 1383–1386

```
1385 Возвращает mTable.empty() ? Coord(0) : mTable.rbegin()->first + Coord(ChildT::DIM - 1)
```

<a id="sym-1876374"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getIndexRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1391 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getIndexRange(CoordBBox & bbox) const
```

AST · строки 1391–1395

```
1393 Записывает в bbox.min() значение this->getMinIndex()
1394 Записывает в bbox.max() значение this->getMaxIndex()
```

<a id="sym-1876375"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasSameTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1404 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasSameTopology(const RootNode<OtherChildType> & other) const
```

AST · строки 1404–1445

```
1406 Операция — using OtherRootT = RootNode<OtherChildType>;
1407 Операция — using OtherMapT = typename OtherRootT::MapType;
1408 Операция — using OtherIterT = typename OtherRootT::MapIter;
1409 Операция — using OtherCIterT = typename OtherRootT::MapCIter;
1411 Если (!hasSameConfiguration(other))
1411   Возвращает false
1414 Объявляет — OtherMapT copyOfOtherTable = other.mTable;
1417 Цикл — for (MapCIter thisIter = mTable.begin(); thisIter != mTable.end(); ++thisIter)
1418   Если (this->isBackgroundTile(thisIter))
1418     Переходит к следующей итерации — continue;
1421   Объявляет — OtherCIterT otherIter = other.findKey(thisIter->first);
1422   Если (otherIter == other.mTable.end())
1422     Возвращает false
1425   Если (isChild(thisIter))
1426     Если (OtherRootT::isTile(otherIter))
1426       Возвращает false
1428     Если (!getChild(thisIter).hasSameTopology(&OtherRootT::getChild(otherIter)))
1428       Возвращает false
1429   Иначе
1430     Если (OtherRootT::isChild(otherIter))
1430       Возвращает false
1431     Если (getTile(thisIter).active != OtherRootT::getTile(otherIter).active)
1431       Возвращает false
1438   Вызывает copyOfOtherTable.erase(otherIter->first)
1441 Цикл — for (OtherIterT i = copyOfOtherTable.begin(), e = copyOfOtherTable.end(); i != e; ++i)
1442   Если (!other.isBackgroundTile(i))
1442     Возвращает false
1444 Возвращает true
```

<a id="sym-1876376"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasSameConfiguration

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1451 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasSameConfiguration(const RootNode<OtherChildType> &)
```

AST · строки 1451–1457

```
1453 Объявляет — std::vector<Index> thisDims, otherDims;
1454 Вызывает RootNode::getNodeLog2Dims(thisDims)
1455 Вызывает RootNode<OtherChildType>::getNodeLog2Dims(otherDims)
1456 Возвращает (thisDims == otherDims)
```

<a id="sym-1876377"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::enforceSameConfiguration

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1463 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::enforceSameConfiguration(const RootNode<OtherChildType> &)
```

AST · строки 1463–1477

```
1465 Объявляет — std::vector<Index> thisDims, otherDims;
1466 Вызывает RootNode::getNodeLog2Dims(thisDims)
1467 Вызывает RootNode<OtherChildType>::getNodeLog2Dims(otherDims)
1468 Если (thisDims != otherDims)
1469   Объявляет — std::ostringstream ostr;
1470   Операция — ostr << "grids have incompatible configurations (" << thisDims[0]
1471   Цикл — for (size_t i = 1, N = thisDims.size(); i < N; ++i)
1471     Операция — ostr << " x " << thisDims[i]
1472   Операция — ostr << " vs. " << otherDims[0]
1473   Цикл — for (size_t i = 1, N = otherDims.size(); i < N; ++i)
1473     Операция — ostr << " x " << otherDims[i]
1474   Операция — ostr << ")"
1475   Вызывает OPENVDB_THROW(TypeError, ostr.str())
```

<a id="sym-1876378"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasCompatibleValueType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1483 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasCompatibleValueType(const RootNode<OtherChildType> &)
```

AST · строки 1483–1487

```
1485 Операция — using OtherValueType = typename OtherChildType::ValueType;
1486 Возвращает CanConvertType</*from=*/OtherValueType, /*to=*/ValueType>::value
```

<a id="sym-1876379"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::enforceCompatibleValueTypes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1493 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::enforceCompatibleValueTypes(const RootNode<OtherChildType> &)
```

AST · строки 1493–1502

```
1495 Операция — using OtherValueType = typename OtherChildType::ValueType;
1496 Если (!CanConvertType</*from=*/OtherValueType, /*to=*/ValueType>::value)
1497   Объявляет — std::ostringstream ostr;
1498   Операция — ostr << "values of type " << typeNameAsString<OtherValueType>() << " cannot be converted to type " << typeNameAsString<ValueType>()
1500   Вызывает OPENVDB_THROW(TypeError, ostr.str())
```

<a id="sym-1876380"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1510 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::memUsage() const
```

AST · строки 1510–1519

```
1512 Объявляет — Index64 sum = sizeof(*this);
1513 Цикл — for (MapCIter iter=mTable.begin(); iter!=mTable.end(); ++iter)
1514   Если (const ChildT *child = iter->second.child)
1515     Обновляет sum операцией += с child->memUsage()
1518 Возвращает sum
```

<a id="sym-1876381"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1524 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::clear()
```

AST · строки 1524–1530

```
1526 Цикл — for (MapIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1527   Операция — delete i->second.child
1529 Вызывает mTable.clear()
```

<a id="sym-1876382"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::evalActiveBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1535 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::evalActiveBoundingBox(CoordBBox & bbox,bool visitVoxels) const
```

AST · строки 1535–1544

```
1537 Цикл — for (MapCIter iter=mTable.begin(); iter!=mTable.end(); ++iter)
1538   Если (const ChildT *child = iter->second.child)
1539     Вызывает child->evalActiveBoundingBox(bbox, visitVoxels)
1540   Иначе
1540     Если (isTileOn(iter))
1541       Вызывает bbox.expand(iter->first, ChildT::DIM)
```

<a id="sym-1876383"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::leafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1549 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::leafCount() const
```

AST · строки 1549–1556

```
1551 Объявляет — Index64 sum = 0;
1552 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1553   Если (isChild(i))
1553     Обновляет sum операцией += с getChild(i).leafCount()
1555 Возвращает sum
```

<a id="sym-1876384"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::nonLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1561 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::nonLeafCount() const
```

AST · строки 1561–1570

```
1563 Объявляет — Index64 sum = 1;
1564 Если (ChildT::LEVEL != 0)
1565   Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1566     Если (isChild(i))
1566       Обновляет sum операцией += с getChild(i).nonLeafCount()
1569 Возвращает sum
```

<a id="sym-1876385"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::childCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1575 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::childCount() const
```

AST · строки 1575–1582

```
1577 Объявляет — Index sum = 0;
1578 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1579   Если (isChild(i))
1579     Операция — ++sum
1581 Возвращает sum
```

<a id="sym-1876386"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::tileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1587 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::tileCount() const
```

AST · строки 1587–1594

```
1589 Объявляет — Index32 sum = 0;
1590 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1591   Если (isTile(i))
1591     Операция — ++sum
1593 Возвращает sum
```

<a id="sym-1876387"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::activeTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1599 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::activeTileCount() const
```

AST · строки 1599–1606

```
1601 Объявляет — Index32 sum = 0;
1602 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1603   Если (isTileOn(i))
1603     Операция — ++sum
1605 Возвращает sum
```

<a id="sym-1876388"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::inactiveTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1611 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::inactiveTileCount() const
```

AST · строки 1611–1618

```
1613 Объявляет — Index32 sum = 0;
1614 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1615   Если (isTileOff(i))
1615     Операция — ++sum
1617 Возвращает sum
```

<a id="sym-1876389"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::onVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1623 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::onVoxelCount() const
```

AST · строки 1623–1634

```
1625 Объявляет — Index64 sum = 0;
1626 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1627   Если (isChild(i))
1628     Обновляет sum операцией += с getChild(i).onVoxelCount()
1629   Иначе
1629     Если (isTileOn(i))
1630       Обновляет sum операцией += с ChildT::NUM_VOXELS
1633 Возвращает sum
```

<a id="sym-1876390"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::offVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1639 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::offVoxelCount() const
```

AST · строки 1639–1650

```
1641 Объявляет — Index64 sum = 0;
1642 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1643   Если (isChild(i))
1644     Обновляет sum операцией += с getChild(i).offVoxelCount()
1645   Иначе
1645     Если (isTileOff(i) && !this->isBackgroundTile(i))
1646       Обновляет sum операцией += с ChildT::NUM_VOXELS
1649 Возвращает sum
```

<a id="sym-1876391"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::onLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1655 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::onLeafVoxelCount() const
```

AST · строки 1655–1662

```
1657 Объявляет — Index64 sum = 0;
1658 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1659   Если (isChild(i))
1659     Обновляет sum операцией += с getChild(i).onLeafVoxelCount()
1661 Возвращает sum
```

<a id="sym-1876392"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::offLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1667 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::offLeafVoxelCount() const
```

AST · строки 1667–1674

```
1669 Объявляет — Index64 sum = 0;
1670 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1671   Если (isChild(i))
1671     Обновляет sum операцией += с getChild(i).offLeafVoxelCount()
1673 Возвращает sum
```

<a id="sym-1876393"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::onTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1678 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::RootNode::onTileCount() const
```

AST · строки 1678–1689

```
1680 Объявляет — Index64 sum = 0;
1681 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1682   Если (isChild(i))
1683     Обновляет sum операцией += с getChild(i).onTileCount()
1684   Иначе
1684     Если (isTileOn(i))
1685       Обновляет sum операцией += с 1
1688 Возвращает sum
```

<a id="sym-1876394"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1693 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::nodeCount(std::vector<Index64> & vec) const
```

AST · строки 1693–1705

```
1695 Вызывает OPENVDB_ASSERT(vec.size() > LEVEL)
1696 Объявляет — Index64 sum = 0;
1697 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1698   Если (isChild(i))
1699     Операция — ++sum
1700     Вызывает getChild(i).nodeCount(vec)
1703 Записывает в vec[LEVEL] значение 1
1704 Записывает в vec[ChildNodeType::LEVEL] значение sum
```

<a id="sym-1876395"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1709 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::nodeCount(std::vector<Index32> & vec) const
```

AST с фрагментами · строки 1709–1723

```
1711 Вызывает OPENVDB_ASSERT(vec.size() > LEVEL)
1712 Объявляет — Index32 sum = 0;
1713 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1714   Если (isChild(i))
1715     Операция — ++sum
1716     Объявляет — OPENVDB_NO_DEPRECATION_WARNING_BEGIN getChild(i).nodeCount(vec);
1718     Операция — OPENVDB_NO_DEPRECATION_WARNING_END
1721 Записывает в vec[LEVEL] значение 1
1722 Записывает в vec[ChildNodeType::LEVEL] значение sum
```

<a id="sym-1876396"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1730 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isValueOn(const Coord & xyz) const
```

AST · строки 1730–1735

```
1732 Объявляет — MapCIter iter = this->findCoord(xyz);
1733 Если (iter == mTable.end() || isTileOff(iter))
1733   Возвращает false
1734 Возвращает isTileOn(iter) ? true : getChild(iter).isValueOn(xyz)
```

<a id="sym-1876397"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1739 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::hasActiveTiles() const
```

AST · строки 1739–1745

```
1741 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
1742   Если (isChild(i) ? getChild(i).hasActiveTiles() : getTile(i).active)
1742     Возвращает true
1744 Возвращает false
```

<a id="sym-1876398"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isValueOnAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1750 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::isValueOnAndCache(const Coord & xyz,AccessorT & acc) const
```

AST · строки 1750–1757

```
1752 Объявляет — MapCIter iter = this->findCoord(xyz);
1753 Если (iter == mTable.end() || isTileOff(iter))
1753   Возвращает false
1754 Если (isTileOn(iter))
1754   Возвращает true
1755 Вызывает acc.insert(xyz, &getChild(iter))
1756 Возвращает getChild(iter).isValueOnAndCache(xyz, acc)
```

<a id="sym-1876399"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1762 · function

```
const typename ChildT::ValueType & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValue(const Coord & xyz) const
```

AST · строки 1762–1767

```
1764 Объявляет — MapCIter iter = this->findCoord(xyz);
1765 Возвращает iter == mTable.end() ? mBackground : (isTile(iter) ? getTile(iter).value : getChild(iter).getValue(xyz))
```

<a id="sym-1876400"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1772 · function

```
const typename ChildT::ValueType & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValueAndCache(const Coord & xyz,AccessorT & acc) const
```

AST · строки 1772–1781

```
1774 Объявляет — MapCIter iter = this->findCoord(xyz);
1775 Если (iter == mTable.end())
1775   Возвращает mBackground
1776 Если (isChild(iter))
1777   Вызывает acc.insert(xyz, &getChild(iter))
1778   Возвращает getChild(iter).getValueAndCache(xyz, acc)
1780 Возвращает getTile(iter).value
```

<a id="sym-1876401"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValueDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1786 · function

```
int openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValueDepth(const Coord & xyz) const
```

AST · строки 1786–1791

```
1788 Объявляет — MapCIter iter = this->findCoord(xyz);
1789 Возвращает iter == mTable.end() ? -1 : (isTile(iter) ? 0 : int(LEVEL) - int(getChild(iter).getValueLevel(xyz)))
```

<a id="sym-1876402"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValueDepthAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1796 · function

```
int openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getValueDepthAndCache(const Coord & xyz,AccessorT & acc) const
```

AST · строки 1796–1803

```
1798 Объявляет — MapCIter iter = this->findCoord(xyz);
1799 Если (iter == mTable.end())
1799   Возвращает -1
1800 Если (isTile(iter))
1800   Возвращает 0
1801 Вызывает acc.insert(xyz, &getChild(iter))
1802 Возвращает int(LEVEL) - int(getChild(iter).getValueLevelAndCache(xyz, acc))
```

<a id="sym-1876403"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1808 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOff(const Coord & xyz)
```

AST · строки 1808–1817

```
1810 Объявляет — MapIter iter = this->findCoord(xyz);
1811 Если (iter != mTable.end() && !isTileOff(iter))
1812   Если (isTileOn(iter))
1813     Вызывает setChild(iter, *new ChildT(xyz, getTile(iter).value, /*active=*/true))
1815   Вызывает getChild(iter).setValueOff(xyz)
```

<a id="sym-1876404"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1822 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setActiveState(const Coord & xyz,bool on)
```

AST · строки 1822–1841

```
1824 Объявляет — ChildT* child = nullptr;
1825 Объявляет — const Coord key = this->coordToKey(xyz);
1826 Объявляет — MapIter iter = this->findKey(key);
1827 Если (iter == mTable.end())
1828   Если (on)
1829     Записывает в child значение new ChildT(xyz, mBackground)
1830     Вызывает mTable.emplace(key, *child)
1831   Иначе
1834 Иначе
1834   Если (isChild(iter))
1835     Записывает в child значение &getChild(iter)
1836   Иначе
1836     Если (on != getTile(iter).active)
1837       Записывает в child значение new ChildT(xyz, getTile(iter).value, !on)
1838       Вызывает setChild(iter, *child)
1840 Если (child)
1840   Вызывает child->setActiveState(xyz, on)
```

<a id="sym-1876405"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1846 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setActiveStateAndCache(const Coord & xyz,bool on,AccessorT & acc)
```

AST · строки 1846–1868

```
1848 Объявляет — ChildT* child = nullptr;
1849 Объявляет — const Coord key = this->coordToKey(xyz);
1850 Объявляет — MapIter iter = this->findKey(key);
1851 Если (iter == mTable.end())
1852   Если (on)
1853     Записывает в child значение new ChildT(xyz, mBackground)
1854     Вызывает mTable.emplace(key, *child)
1855   Иначе
1858 Иначе
1858   Если (isChild(iter))
1859     Записывает в child значение &getChild(iter)
1860   Иначе
1860     Если (on != getTile(iter).active)
1861       Записывает в child значение new ChildT(xyz, getTile(iter).value, !on)
1862       Вызывает setChild(iter, *child)
1864 Если (child)
1865   Вызывает acc.insert(xyz, child)
1866   Вызывает child->setActiveStateAndCache(xyz, on, acc)
```

<a id="sym-1876406"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1873 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOff(const Coord & xyz,const ValueType & value)
```

AST · строки 1873–1890

```
1875 Объявляет — ChildT* child = nullptr;
1876 Объявляет — const Coord key = this->coordToKey(xyz);
1877 Объявляет — MapIter iter = this->findKey(key);
1878 Если (iter == mTable.end())
1879   Если (!math::isExactlyEqual(mBackground, value))
1880     Записывает в child значение new ChildT(xyz, mBackground)
1881     Вызывает mTable.emplace(key, *child)
1883 Иначе
1883   Если (isChild(iter))
1884     Записывает в child значение &getChild(iter)
1885   Иначе
1885     Если (isTileOn(iter) || !math::isExactlyEqual(getTile(iter).value, value))
1886       Записывает в child значение new ChildT(xyz, getTile(iter).value, isTileOn(iter))
1887       Вызывает setChild(iter, *child)
1889 Если (child)
1889   Вызывает child->setValueOff(xyz, value)
```

<a id="sym-1876407"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOffAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1895 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOffAndCache(const Coord & xyz,const ValueType & value,AccessorT & acc)
```

AST · строки 1895–1915

```
1897 Объявляет — ChildT* child = nullptr;
1898 Объявляет — const Coord key = this->coordToKey(xyz);
1899 Объявляет — MapIter iter = this->findKey(key);
1900 Если (iter == mTable.end())
1901   Если (!math::isExactlyEqual(mBackground, value))
1902     Записывает в child значение new ChildT(xyz, mBackground)
1903     Вызывает mTable.emplace(key, *child)
1905 Иначе
1905   Если (isChild(iter))
1906     Записывает в child значение &getChild(iter)
1907   Иначе
1907     Если (isTileOn(iter) || !math::isExactlyEqual(getTile(iter).value, value))
1908       Записывает в child значение new ChildT(xyz, getTile(iter).value, isTileOn(iter))
1909       Вызывает setChild(iter, *child)
1911 Если (child)
1912   Вызывает acc.insert(xyz, child)
1913   Вызывает child->setValueOffAndCache(xyz, value, acc)
```

<a id="sym-1876408"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1920 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOn(const Coord & xyz,const ValueType & value)
```

AST · строки 1920–1935

```
1922 Объявляет — ChildT* child = nullptr;
1923 Объявляет — const Coord key = this->coordToKey(xyz);
1924 Объявляет — MapIter iter = this->findKey(key);
1925 Если (iter == mTable.end())
1926   Записывает в child значение new ChildT(xyz, mBackground)
1927   Вызывает mTable.emplace(key, *child)
1928 Иначе
1928   Если (isChild(iter))
1929     Записывает в child значение &getChild(iter)
1930   Иначе
1930     Если (isTileOff(iter) || !math::isExactlyEqual(getTile(iter).value, value))
1931       Записывает в child значение new ChildT(xyz, getTile(iter).value, isTileOn(iter))
1932       Вызывает setChild(iter, *child)
1934 Если (child)
1934   Вызывает child->setValueOn(xyz, value)
```

<a id="sym-1876409"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1940 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueAndCache(const Coord & xyz,const ValueType & value,AccessorT & acc)
```

AST · строки 1940–1958

```
1942 Объявляет — ChildT* child = nullptr;
1943 Объявляет — const Coord key = this->coordToKey(xyz);
1944 Объявляет — MapIter iter = this->findKey(key);
1945 Если (iter == mTable.end())
1946   Записывает в child значение new ChildT(xyz, mBackground)
1947   Вызывает mTable.emplace(key, *child)
1948 Иначе
1948   Если (isChild(iter))
1949     Записывает в child значение &getChild(iter)
1950   Иначе
1950     Если (isTileOff(iter) || !math::isExactlyEqual(getTile(iter).value, value))
1951       Записывает в child значение new ChildT(xyz, getTile(iter).value, isTileOn(iter))
1952       Вызывает setChild(iter, *child)
1954 Если (child)
1955   Вызывает acc.insert(xyz, child)
1956   Вызывает child->setValueAndCache(xyz, value, acc)
```

<a id="sym-1876410"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1963 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOnly(const Coord & xyz,const ValueType & value)
```

AST · строки 1963–1978

```
1965 Объявляет — ChildT* child = nullptr;
1966 Объявляет — const Coord key = this->coordToKey(xyz);
1967 Объявляет — MapIter iter = this->findKey(key);
1968 Если (iter == mTable.end())
1969   Записывает в child значение new ChildT(xyz, mBackground)
1970   Вызывает mTable.emplace(key, *child)
1971 Иначе
1971   Если (isChild(iter))
1972     Записывает в child значение &getChild(iter)
1973   Иначе
1973     Если (!math::isExactlyEqual(getTile(iter).value, value))
1974       Записывает в child значение new ChildT(xyz, getTile(iter).value, isTileOn(iter))
1975       Вызывает setChild(iter, *child)
1977 Если (child)
1977   Вызывает child->setValueOnly(xyz, value)
```

<a id="sym-1876411"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOnlyAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 1983 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setValueOnlyAndCache(const Coord & xyz,const ValueType & value,AccessorT & acc)
```

AST · строки 1983–2001

```
1985 Объявляет — ChildT* child = nullptr;
1986 Объявляет — const Coord key = this->coordToKey(xyz);
1987 Объявляет — MapIter iter = this->findKey(key);
1988 Если (iter == mTable.end())
1989   Записывает в child значение new ChildT(xyz, mBackground)
1990   Вызывает mTable.emplace(key, *child)
1991 Иначе
1991   Если (isChild(iter))
1992     Записывает в child значение &getChild(iter)
1993   Иначе
1993     Если (!math::isExactlyEqual(getTile(iter).value, value))
1994       Записывает в child значение new ChildT(xyz, getTile(iter).value, isTileOn(iter))
1995       Вызывает setChild(iter, *child)
1997 Если (child)
1998   Вызывает acc.insert(xyz, child)
1999   Вызывает child->setValueOnlyAndCache(xyz, value, acc)
```

<a id="sym-1876412"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2007 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValue(const Coord & xyz,const ModifyOp & op)
```

AST · строки 2007–2035

```
2009 Объявляет — ChildT* child = nullptr;
2010 Объявляет — const Coord key = this->coordToKey(xyz);
2011 Объявляет — MapIter iter = this->findKey(key);
2012 Если (iter == mTable.end())
2013   Записывает в child значение new ChildT(xyz, mBackground)
2014   Вызывает mTable.emplace(key, *child)
2015 Иначе
2015   Если (isChild(iter))
2016     Записывает в child значение &getChild(iter)
2017   Иначе
2020     Объявляет — bool createChild = isTileOff(iter);
2021     Если (!createChild)
2024       Объявляет — const ValueType& tileVal = getTile(iter).value;
2025       Объявляет — ValueType modifiedVal = tileVal;
2026       Вызывает op(modifiedVal)
2027       Записывает в createChild значение !math::isExactlyEqual(tileVal, modifiedVal)
2029     Если (createChild)
2030       Записывает в child значение new ChildT(xyz, getTile(iter).value, isTileOn(iter))
2031       Вызывает setChild(iter, *child)
2034 Если (child)
2034   Вызывает child->modifyValue(xyz, op)
```

<a id="sym-1876413"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2040 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValueAndCache(const Coord & xyz,const ModifyOp & op,AccessorT & acc)
```

AST · строки 2040–2071

```
2042 Объявляет — ChildT* child = nullptr;
2043 Объявляет — const Coord key = this->coordToKey(xyz);
2044 Объявляет — MapIter iter = this->findKey(key);
2045 Если (iter == mTable.end())
2046   Записывает в child значение new ChildT(xyz, mBackground)
2047   Вызывает mTable.emplace(key, *child)
2048 Иначе
2048   Если (isChild(iter))
2049     Записывает в child значение &getChild(iter)
2050   Иначе
2053     Объявляет — bool createChild = isTileOff(iter);
2054     Если (!createChild)
2057       Объявляет — const ValueType& tileVal = getTile(iter).value;
2058       Объявляет — ValueType modifiedVal = tileVal;
2059       Вызывает op(modifiedVal)
2060       Записывает в createChild значение !math::isExactlyEqual(tileVal, modifiedVal)
2062     Если (createChild)
2063       Записывает в child значение new ChildT(xyz, getTile(iter).value, isTileOn(iter))
2064       Вызывает setChild(iter, *child)
2067 Если (child)
2068   Вызывает acc.insert(xyz, child)
2069   Вызывает child->modifyValueAndCache(xyz, op, acc)
```

<a id="sym-1876414"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValueAndActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2077 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValueAndActiveState(const Coord & xyz,const ModifyOp & op)
```

AST · строки 2077–2100

```
2079 Объявляет — ChildT* child = nullptr;
2080 Объявляет — const Coord key = this->coordToKey(xyz);
2081 Объявляет — MapIter iter = this->findKey(key);
2082 Если (iter == mTable.end())
2083   Записывает в child значение new ChildT(xyz, mBackground)
2084   Вызывает mTable.emplace(key, *child)
2085 Иначе
2085   Если (isChild(iter))
2086     Записывает в child значение &getChild(iter)
2087   Иначе
2088     Объявляет — const Tile& tile = getTile(iter);
2089     Объявляет — bool modifiedState = tile.active;
2090     Объявляет — ValueType modifiedVal = tile.value;
2091     Вызывает op(modifiedVal, modifiedState)
2094     Если (modifiedState != tile.active || !math::isExactlyEqual(modifiedVal, tile.value))
2095       Записывает в child значение new ChildT(xyz, tile.value, tile.active)
2096       Вызывает setChild(iter, *child)
2099 Если (child)
2099   Вызывает child->modifyValueAndActiveState(xyz, op)
```

<a id="sym-1876415"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValueAndActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2105 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::modifyValueAndActiveStateAndCache(const Coord & xyz,const ModifyOp & op,AccessorT & acc)
```

AST · строки 2105–2132

```
2108 Объявляет — ChildT* child = nullptr;
2109 Объявляет — const Coord key = this->coordToKey(xyz);
2110 Объявляет — MapIter iter = this->findKey(key);
2111 Если (iter == mTable.end())
2112   Записывает в child значение new ChildT(xyz, mBackground)
2113   Вызывает mTable.emplace(key, *child)
2114 Иначе
2114   Если (isChild(iter))
2115     Записывает в child значение &getChild(iter)
2116   Иначе
2117     Объявляет — const Tile& tile = getTile(iter);
2118     Объявляет — bool modifiedState = tile.active;
2119     Объявляет — ValueType modifiedVal = tile.value;
2120     Вызывает op(modifiedVal, modifiedState)
2123     Если (modifiedState != tile.active || !math::isExactlyEqual(modifiedVal, tile.value))
2124       Записывает в child значение new ChildT(xyz, tile.value, tile.active)
2125       Вызывает setChild(iter, *child)
2128 Если (child)
2129   Вызывает acc.insert(xyz, child)
2130   Вызывает child->modifyValueAndActiveStateAndCache(xyz, op, acc)
```

<a id="sym-1876416"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2137 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeValue(const Coord & xyz,ValueType & value) const
```

AST · строки 2137–2148

```
2139 Объявляет — MapCIter iter = this->findCoord(xyz);
2140 Если (iter == mTable.end())
2141   Записывает в value значение mBackground
2142   Возвращает false
2143 Иначе
2143   Если (isChild(iter))
2144     Возвращает getChild(iter).probeValue(xyz, value)
2146 Записывает в value значение getTile(iter).value
2147 Возвращает isTileOn(iter)
```

<a id="sym-1876417"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeValueAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2153 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeValueAndCache(const Coord & xyz,ValueType & value,AccessorT & acc) const
```

AST · строки 2153–2165

```
2155 Объявляет — MapCIter iter = this->findCoord(xyz);
2156 Если (iter == mTable.end())
2157   Записывает в value значение mBackground
2158   Возвращает false
2159 Иначе
2159   Если (isChild(iter))
2160     Вызывает acc.insert(xyz, &getChild(iter))
2161     Возвращает getChild(iter).probeValueAndCache(xyz, value, acc)
2163 Записывает в value значение getTile(iter).value
2164 Возвращает isTileOn(iter)
```

<a id="sym-1876418"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2173 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::fill(const CoordBBox & bbox,const ValueType & value,bool active)
```

AST · строки 2173–2226

```
2175 Если (bbox.empty())
2175   Завершает вызов без значения
2179 Объявляет — Coord xyz, tileMax;
2180 Цикл — for (int x = bbox.min().x(); x <= bbox.max().x(); x = tileMax.x() + 1)
2181   Вызывает xyz.setX(x)
2182   Цикл — for (int y = bbox.min().y(); y <= bbox.max().y(); y = tileMax.y() + 1)
2183     Вызывает xyz.setY(y)
2184     Цикл — for (int z = bbox.min().z(); z <= bbox.max().z(); z = tileMax.z() + 1)
2185       Вызывает xyz.setZ(z)
2188       Объявляет — Coord tileMin = coordToKey(xyz);
2189       Записывает в tileMax значение tileMin.offsetBy(ChildT::DIM - 1)
2191       Если (xyz != tileMin || Coord::lessThan(bbox.max(), tileMax))
2195         Объявляет — ChildT* child = nullptr;
2196         Объявляет — MapIter iter = this->findKey(tileMin);
2197         Если (iter == mTable.end())
2200           Записывает в child значение new ChildT(xyz, mBackground)
2201           Вызывает mTable.emplace(tileMin, *child)
2202         Иначе
2202           Если (isTile(iter))
2205             Объявляет — const Tile& tile = getTile(iter);
2206             Записывает в child значение new ChildT(xyz, tile.value, tile.active)
2207             Вызывает setChild(iter, *child)
2208           Иначе
2208             Если (isChild(iter))
2209               Записывает в child значение &getChild(iter)
2212         Если (child)
2213           Объявляет — const Coord tmp = Coord::minComponent(bbox.max(), tileMax);
2214           Вызывает child->fill(CoordBBox(xyz, tmp), value, active)
2216       Иначе
2220         Объявляет — MapIter iter = this->findOrAddCoord(tileMin);
2221         Вызывает setTile(iter, Tile(value, active))
```

<a id="sym-1876419"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::denseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2231 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::denseFill(const CoordBBox & bbox,const ValueType & value,bool active)
```

AST · строки 2231–2273

```
2233 Если (bbox.empty())
2233   Завершает вызов без значения
2235 Если (active && mTable.empty())
2238   Вызывает sparseFill(bbox, value, active)
2239   Вызывает voxelizeActiveTiles(/*threaded=*/true)
2240   Завершает вызов без значения
2245 Объявляет — Coord xyz, tileMin, tileMax;
2246 Цикл — for (int x = bbox.min().x(); x <= bbox.max().x(); x = tileMax.x() + 1)
2247   Вызывает xyz.setX(x)
2248   Цикл — for (int y = bbox.min().y(); y <= bbox.max().y(); y = tileMax.y() + 1)
2249     Вызывает xyz.setY(y)
2250     Цикл — for (int z = bbox.min().z(); z <= bbox.max().z(); z = tileMax.z() + 1)
2251       Вызывает xyz.setZ(z)
2254       Записывает в tileMin значение coordToKey(xyz)
2255       Записывает в tileMax значение tileMin.offsetBy(ChildT::DIM - 1)
2259       Объявляет — const auto iter = findOrAddCoord(tileMin);
2261       Если (isTile(iter))
2264         Объявляет — const auto& tile = getTile(iter);
2265         Объявляет — auto* child = new ChildT{tileMin, tile.value, tile.active};
2266         Вызывает setChild(iter, *child)
2269       Вызывает getChild(iter).denseFill(bbox, value, active)
```

<a id="sym-1876420"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::voxelizeActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2281 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::voxelizeActiveTiles(bool threaded)
```

AST · строки 2281–2298

```
2287 Цикл — for (MapIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
2288   Если (this->isTileOff(i))
2288     Переходит к следующей итерации — continue;
2289   Объявляет — ChildT* child = i->second.child;
2290   Если (child == nullptr)
2293     Записывает в child значение new ChildT{i->first, this->getTile(i).value, true}
2294     Записывает в i->second.child значение child
2296   Вызывает child->voxelizeActiveTiles(threaded)
```

<a id="sym-1876421"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::copyToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2307 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::copyToDense(const CoordBBox & bbox,DenseT & dense) const
```

AST · строки 2307–2344

```
2309 Операция — using DenseValueType = typename DenseT::ValueType;
2311 Объявляет — const size_t xStride = dense.xStride(), yStride = dense.yStride(), zStride = dense.zStride();
2312 Объявляет — const Coord& min = dense.bbox().min();
2313 Объявляет — CoordBBox nodeBBox;
2314 Цикл — for (Coord xyz = bbox.min(); xyz[0] <= bbox.max()[0]; xyz[0] = nodeBBox.max()[0] + 1)
2315   Цикл — for (xyz[1] = bbox.min()[1]; xyz[1] <= bbox.max()[1]; xyz[1] = nodeBBox.max()[1] + 1)
2316     Цикл — for (xyz[2] = bbox.min()[2]; xyz[2] <= bbox.max()[2]; xyz[2] = nodeBBox.max()[2] + 1)
2319       Записывает в nodeBBox значение CoordBBox::createCube(coordToKey(xyz), ChildT::DIM)
2322       Объявляет — CoordBBox sub(xyz, Coord::minComponent(bbox.max(), nodeBBox.max()));
2324       Объявляет — MapCIter iter = this->findKey(nodeBBox.min());
2325       Если (iter != mTable.end() && isChild(iter))
2326         Вызывает getChild(iter).copyToDense(sub, dense)
2327       Иначе
2328         Объявляет — const ValueType value = iter==mTable.end() ? mBackground : getTile(iter).value;
2329         Вызывает sub.translate(-min)
2330         Объявляет — DenseValueType* a0 = dense.data() + zStride*sub.min()[2];
2331         Цикл — for (Int32 x=sub.min()[0], ex=sub.max()[0]+1; x<ex; ++x)
2332           Объявляет — DenseValueType* a1 = a0 + x*xStride;
2333           Цикл — for (Int32 y=sub.min()[1], ey=sub.max()[1]+1; y<ey; ++y)
2334             Объявляет — DenseValueType* a2 = a1 + y*yStride;
2335             Цикл — for (Int32 z=sub.min()[2], ez=sub.max()[2]+1; z<ez; ++z, a2 += zStride)
2336               Записывает в *a2 значение DenseValueType(value)
```

<a id="sym-1876422"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2351 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::writeTopology(std::ostream & os,bool toHalf) const
```

AST · строки 2351–2382

```
2353 Если (!toHalf)
2354   Вызывает os.write(reinterpret_cast<const char*>(&mBackground), sizeof(ValueType))
2355 Иначе
2356   Объявляет — ValueType truncatedVal = io::truncateRealToHalf(mBackground);
2357   Вызывает os.write(reinterpret_cast<const char*>(&truncatedVal), sizeof(ValueType))
2359 Вызывает io::setGridBackgroundValuePtr(os, &mBackground)
2361 Объявляет — const Index numTiles = this->tileCount(), numChildren = this->childCount();
2362 Вызывает os.write(reinterpret_cast<const char*>(&numTiles), sizeof(Index))
2363 Вызывает os.write(reinterpret_cast<const char*>(&numChildren), sizeof(Index))
2365 Если (numTiles == 0 && numChildren == 0)
2365   Возвращает false
2368 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
2369   Если (isChild(i))
2369     Переходит к следующей итерации — continue;
2370   Вызывает os.write(reinterpret_cast<const char*>(i->first.asPointer()), 3 * sizeof(Int32))
2371   Вызывает os.write(reinterpret_cast<const char*>(&getTile(i).value), sizeof(ValueType))
2372   Вызывает os.write(reinterpret_cast<const char*>(&getTile(i).active), sizeof(bool))
2375 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
2376   Если (isTile(i))
2376     Переходит к следующей итерации — continue;
2377   Вызывает os.write(reinterpret_cast<const char*>(i->first.asPointer()), 3 * sizeof(Int32))
2378   Вызывает getChild(i).writeTopology(os, toHalf)
2381 Возвращает true
```

<a id="sym-1876423"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2387 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::readTopology(std::istream & is,bool fromHalf)
```

AST · строки 2387–2427

```
2389 Вызывает io::checkFormatVersion(is)
2392 Вызывает this->clear()
2396 Вызывает is.read(reinterpret_cast<char*>(&mBackground), sizeof(ValueType))
2397 Вызывает io::setGridBackgroundValuePtr(is, &mBackground)
2399 Объявляет — Index numTiles = 0, numChildren = 0;
2400 Вызывает is.read(reinterpret_cast<char*>(&numTiles), sizeof(Index))
2401 Вызывает is.read(reinterpret_cast<char*>(&numChildren), sizeof(Index))
2403 Если (numTiles == 0 && numChildren == 0)
2403   Возвращает false
2405 Объявляет — Int32 vec[3];
2406 Объявляет — ValueType value;
2407 Объявляет — bool active;
2410 Цикл — for (Index n = 0; n < numTiles; ++n)
2411   Вызывает is.read(reinterpret_cast<char*>(vec), 3 * sizeof(Int32))
2412   Вызывает is.read(reinterpret_cast<char*>(&value), sizeof(ValueType))
2413   Вызывает is.read(reinterpret_cast<char*>(&active), sizeof(bool))
2414   Вызывает mTable.emplace(Coord(vec), Tile(value, active))
2418 Цикл — for (Index n = 0; n < numChildren; ++n)
2419   Вызывает is.read(reinterpret_cast<char*>(vec), 3 * sizeof(Int32))
2420   Объявляет — Coord origin(vec);
2421   Объявляет — ChildT* child = new ChildT(PartialCreate(), origin, mBackground);
2422   Вызывает child->readTopology(is, fromHalf)
2423   Вызывает mTable.emplace(Coord(vec), *child)
2426 Возвращает true
```

<a id="sym-1876424"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2432 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::writeBuffers(std::ostream & os,bool toHalf) const
```

AST · строки 2432–2437

```
2434 Цикл — for (MapCIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
2435   Если (isChild(i))
2435     Вызывает getChild(i).writeBuffers(os, toHalf)
```

<a id="sym-1876425"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2442 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::readBuffers(std::istream & is,bool fromHalf)
```

AST · строки 2442–2447

```
2444 Цикл — for (MapIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
2445   Если (isChild(i))
2445     Вызывает getChild(i).readBuffers(is, fromHalf)
```

<a id="sym-1876426"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2452 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::readBuffers(std::istream & is,const CoordBBox & clipBBox,bool fromHalf)
```

AST · строки 2452–2468

```
2454 Объявляет — const Tile bgTile(mBackground, /*active=*/false);
2456 Цикл — for (MapIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
2457   Если (isChild(i))
2462     Объявляет — ChildT& child = getChild(i);
2463     Вызывает child.readBuffers(is, clipBBox, fromHalf)
2467 Вызывает this->clip(clipBBox)
```

<a id="sym-1876427"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2476 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::clip(const CoordBBox & clipBBox)
```

AST · строки 2476–2508

```
2478 Объявляет — const Tile bgTile(mBackground, /*active=*/false);
2482 Объявляет — MapType copyOfTable(mTable);
2483 Цикл — for (MapIter i = copyOfTable.begin(), e = copyOfTable.end(); i != e; ++i)
2484   Объявляет — const Coord& xyz = i->first;
2485   Объявляет — CoordBBox tileBBox(xyz, xyz.offsetBy(ChildT::DIM - 1));
2486   Если (!clipBBox.hasOverlap(tileBBox))
2488     Вызывает setTile(this->findCoord(xyz), bgTile)
2489     Вызывает mTable.erase(xyz)
2490   Иначе
2490     Если (!clipBBox.isInside(tileBBox))
2493       Если (isChild(i))
2494         Вызывает getChild(i).clip(clipBBox, mBackground)
2495       Иначе
2498         Вызывает tileBBox.intersect(clipBBox)
2499         Объявляет — const Tile& origTile = getTile(i);
2500         Вызывает setTile(this->findCoord(xyz), bgTile)
2501         Вызывает this->sparseFill(tileBBox, origTile.value, origTile.active)
2503     Иначе
2507 Вызывает this->prune()
```

<a id="sym-1876428"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::prune

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2516 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::prune(const ValueType & tolerance)
```

AST · строки 2516–2528

```
2518 Объявляет — bool state = false;
2519 Объявляет — ValueType value = zeroVal<ValueType>();
2520 Цикл — for (MapIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
2521   Если (this->isTile(i))
2521     Переходит к следующей итерации — continue;
2522   Вызывает this->getChild(i).prune(tolerance)
2523   Если (this->getChild(i).isConstant(value, state, tolerance))
2524     Вызывает this->setTile(i, Tile(value, state))
2527 Вызывает this->eraseBackgroundTiles()
```

<a id="sym-1876429"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::stealNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2537 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::stealNode(const Coord & xyz,const ValueType & value,bool state)
```

AST с фрагментами · строки 2537–2548

```
2539 Если ((NodeT::LEVEL == ChildT::LEVEL && !(std::is_same<NodeT, ChildT>::value)) || NodeT::LEVEL > ChildT::LEVEL)
2540   Возвращает nullptr
2541 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN MapIter iter = this->findCoord(xyz);
2543 Если (iter == mTable.end() || isTile(iter))
2543   Возвращает nullptr
2544 Возвращает (std::is_same<NodeT, ChildT>::value) ? reinterpret_cast<NodeT*>(&stealChild(iter, Tile(value, state))) : getChild(iter).template stealNode<NodeT>(xyz, value, state)
2547 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1876430"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2556 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addLeaf(LeafNodeType * leaf)
```

AST · строки 2556–2586

```
2558 Если (leaf == nullptr)
2558   Завершает вызов без значения
2559 Объявляет — ChildT* child = nullptr;
2560 Объявляет — const Coord& xyz = leaf->origin();
2561 Объявляет — const Coord key = this->coordToKey(xyz);
2562 Объявляет — MapIter iter = this->findKey(key);
2563 Если (iter == mTable.end())
2564   Если (ChildT::LEVEL>0)
2565     Записывает в child значение new ChildT(xyz, mBackground, false)
2566   Иначе
2567     Записывает в child значение reinterpret_cast<ChildT*>(leaf)
2569   Вызывает mTable.emplace(key, *child)
2570 Иначе
2570   Если (isChild(iter))
2571     Если (ChildT::LEVEL>0)
2572       Записывает в child значение &getChild(iter)
2573     Иначе
2574       Записывает в child значение reinterpret_cast<ChildT*>(leaf)
2575       Вызывает setChild(iter, *child)
2577   Иначе
2578     Если (ChildT::LEVEL>0)
2579       Записывает в child значение new ChildT(xyz, getTile(iter).value, isTileOn(iter))
2580     Иначе
2581       Записывает в child значение reinterpret_cast<ChildT*>(leaf)
2583     Вызывает setChild(iter, *child)
2585 Вызывает child->addLeaf(leaf)
```

<a id="sym-1876431"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2592 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addLeafAndCache(LeafNodeType * leaf,AccessorT & acc)
```

AST · строки 2592–2623

```
2594 Если (leaf == nullptr)
2594   Завершает вызов без значения
2595 Объявляет — ChildT* child = nullptr;
2596 Объявляет — const Coord& xyz = leaf->origin();
2597 Объявляет — const Coord key = this->coordToKey(xyz);
2598 Объявляет — MapIter iter = this->findKey(key);
2599 Если (iter == mTable.end())
2600   Если (ChildT::LEVEL>0)
2601     Записывает в child значение new ChildT(xyz, mBackground, false)
2602   Иначе
2603     Записывает в child значение reinterpret_cast<ChildT*>(leaf)
2605   Вызывает mTable.emplace(key, *child)
2606 Иначе
2606   Если (isChild(iter))
2607     Если (ChildT::LEVEL>0)
2608       Записывает в child значение &getChild(iter)
2609     Иначе
2610       Записывает в child значение reinterpret_cast<ChildT*>(leaf)
2611       Вызывает setChild(iter, *child)
2613   Иначе
2614     Если (ChildT::LEVEL>0)
2615       Записывает в child значение new ChildT(xyz, getTile(iter).value, isTileOn(iter))
2616     Иначе
2617       Записывает в child значение reinterpret_cast<ChildT*>(leaf)
2619     Вызывает setChild(iter, *child)
2621 Вызывает acc.insert(xyz, child)
2622 Вызывает child->addLeafAndCache(leaf, acc)
```

<a id="sym-1876432"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2627 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addChild(ChildT * child)
```

AST · строки 2627–2639

```
2629 Если (!child)
2629   Возвращает false
2630 Объявляет — const Coord& xyz = child->origin();
2631 Объявляет — const Coord key = this->coordToKey(xyz);
2632 Объявляет — MapIter iter = this->findKey(key);
2633 Если (iter == mTable.end())
2634   Вызывает mTable.emplace(key, *child)
2635 Иначе
2636   Вызывает setChild(iter, *child)
2638 Возвращает true
```

<a id="sym-1876433"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2643 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::setOrigin(const Coord & origin)
```

AST · строки 2643–2649

```
2645 Если (origin != Coord(0,0,0))
2646   Вызывает OPENVDB_THROW(ValueError, "RootNode::setOrigin: non-zero offsets are currently not supported")
2648 Записывает в mOrigin значение origin
```

<a id="sym-1876434"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2653 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addTile(const Coord & xyz,const ValueType & value,bool state)
```

AST · строки 2653–2662

```
2655 Объявляет — const Coord key = this->coordToKey(xyz);
2656 Объявляет — MapIter iter = this->findKey(key);
2657 Если (iter == mTable.end())
2658   Вызывает mTable.emplace(key, Tile(value, state))
2659 Иначе
2660   Вызывает setTile(iter, Tile(value, state))
```

<a id="sym-1876435"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2666 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addTile(Index level,const Coord & xyz,const ValueType & value,bool state)
```

AST · строки 2666–2696

```
2669 Если (LEVEL >= level)
2670   Объявляет — const Coord key = this->coordToKey(xyz);
2671   Объявляет — MapIter iter = this->findKey(key);
2672   Если (iter == mTable.end())
2673     Если (LEVEL > level)
2674       Объявляет — ChildT* child = new ChildT(xyz, mBackground, false);
2675       Вызывает mTable.emplace(key, *child)
2676       Вызывает child->addTile(level, xyz, value, state)
2677     Иначе
2678       Вызывает mTable.emplace(key, Tile(value, state))
2680   Иначе
2680     Если (isChild(iter))
2681       Если (LEVEL > level)
2682         Вызывает getChild(iter).addTile(level, xyz, value, state)
2683       Иначе
2684         Вызывает setTile(iter, Tile(value, state))
2686     Иначе
2687       Если (LEVEL > level)
2688         Объявляет — ChildT* child = new ChildT(xyz, getTile(iter).value, isTileOn(iter));
2689         Вызывает setChild(iter, *child)
2690         Вызывает child->addTile(level, xyz, value, state)
2691       Иначе
2692         Вызывает setTile(iter, Tile(value, state))
```

<a id="sym-1876436"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addTileAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2702 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::addTileAndCache(Index level,const Coord & xyz,const ValueType & value,bool state,AccessorT & acc)
```

AST · строки 2702–2736

```
2705 Если (LEVEL >= level)
2706   Объявляет — const Coord key = this->coordToKey(xyz);
2707   Объявляет — MapIter iter = this->findKey(key);
2708   Если (iter == mTable.end())
2709     Если (LEVEL > level)
2710       Объявляет — ChildT* child = new ChildT(xyz, mBackground, false);
2711       Вызывает acc.insert(xyz, child)
2712       Вызывает mTable.emplace(key, *child)
2713       Вызывает child->addTileAndCache(level, xyz, value, state, acc)
2714     Иначе
2715       Вызывает mTable.emplace(key, Tile(value, state))
2717   Иначе
2717     Если (isChild(iter))
2718       Если (LEVEL > level)
2719         Объявляет — ChildT* child = &getChild(iter);
2720         Вызывает acc.insert(xyz, child)
2721         Вызывает child->addTileAndCache(level, xyz, value, state, acc)
2722       Иначе
2723         Вызывает setTile(iter, Tile(value, state))
2725     Иначе
2726       Если (LEVEL > level)
2727         Объявляет — ChildT* child = new ChildT(xyz, getTile(iter).value, isTileOn(iter));
2728         Вызывает acc.insert(xyz, child)
2729         Вызывает setChild(iter, *child)
2730         Вызывает child->addTileAndCache(level, xyz, value, state, acc)
2731       Иначе
2732         Вызывает setTile(iter, Tile(value, state))
```

<a id="sym-1876437"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::deleteChildOrTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2741 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::deleteChildOrTile(const Coord & xyz)
```

AST · строки 2741–2752

```
2743 Объявляет — Coord key = this->coordToKey(xyz);
2744 Объявляет — MapIter iter = this->findKey(key);
2745 Если (iter != mTable.end())
2747   Если (isChild(iter))
2747     Операция — delete iter->second.child
2748   Вызывает mTable.erase(iter)
2749   Возвращает true
2751 Возвращает false
```

<a id="sym-1876438"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::touchLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2760 · function

```
ChildT::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::touchLeaf(const Coord & xyz)
```

AST · строки 2760–2775

```
2762 Объявляет — ChildT* child = nullptr;
2763 Объявляет — const Coord key = this->coordToKey(xyz);
2764 Объявляет — MapIter iter = this->findKey(key);
2765 Если (iter == mTable.end())
2766   Записывает в child значение new ChildT(xyz, mBackground, false)
2767   Вызывает mTable.emplace(key, *child)
2768 Иначе
2768   Если (isChild(iter))
2769     Записывает в child значение &getChild(iter)
2770   Иначе
2771     Записывает в child значение new ChildT(xyz, getTile(iter).value, isTileOn(iter))
2772     Вызывает setChild(iter, *child)
2774 Возвращает child->touchLeaf(xyz)
```

<a id="sym-1876439"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::touchLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2781 · function

```
ChildT::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::touchLeafAndCache(const Coord & xyz,AccessorT & acc)
```

AST · строки 2781–2797

```
2783 Объявляет — ChildT* child = nullptr;
2784 Объявляет — const Coord key = this->coordToKey(xyz);
2785 Объявляет — MapIter iter = this->findKey(key);
2786 Если (iter == mTable.end())
2787   Записывает в child значение new ChildT(xyz, mBackground, false)
2788   Вызывает mTable.emplace(key, *child)
2789 Иначе
2789   Если (isChild(iter))
2790     Записывает в child значение &getChild(iter)
2791   Иначе
2792     Записывает в child значение new ChildT(xyz, getTile(iter).value, isTileOn(iter))
2793     Вызывает setChild(iter, *child)
2795 Вызывает acc.insert(xyz, child)
2796 Возвращает child->touchLeafAndCache(xyz, acc)
```

<a id="sym-1876440"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2806 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeNode(const Coord & xyz)
```

AST с фрагментами · строки 2806–2818

```
2808 Если ((NodeT::LEVEL == ChildT::LEVEL && !(std::is_same<NodeT, ChildT>::value)) || NodeT::LEVEL > ChildT::LEVEL)
2809   Возвращает nullptr
2810 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN MapIter iter = this->findCoord(xyz);
2812 Если (iter == mTable.end() || isTile(iter))
2812   Возвращает nullptr
2813 Объявляет — ChildT* child = &getChild(iter);
2814 Возвращает (std::is_same<NodeT, ChildT>::value) ? reinterpret_cast<NodeT*>(child) : child->template probeNode<NodeT>(xyz)
2817 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1876441"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2824 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeNode(const Coord & xyz) const
```

AST · строки 2824–2827

```
2826 Возвращает this->template probeConstNode<NodeT>(xyz)
```

<a id="sym-1876442"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2833 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstNode(const Coord & xyz) const
```

AST с фрагментами · строки 2833–2845

```
2835 Если ((NodeT::LEVEL == ChildT::LEVEL && !(std::is_same<NodeT, ChildT>::value)) || NodeT::LEVEL > ChildT::LEVEL)
2836   Возвращает nullptr
2837 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN MapCIter iter = this->findCoord(xyz);
2839 Если (iter == mTable.end() || isTile(iter))
2839   Возвращает nullptr
2840 Объявляет — const ChildT* child = &getChild(iter);
2841 Возвращает (std::is_same<NodeT, ChildT>::value) ? reinterpret_cast<const NodeT*>(child) : child->template probeConstNode<NodeT>(xyz)
2844 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1876443"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2850 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probe(const Coord & xyz,ChildNodeType * & child,ValueType & value,bool & active)
```

AST · строки 2850–2865

```
2852 Объявляет — MapIter iter = this->findCoord(xyz);
2853 Если (iter == mTable.end())
2854   Записывает в child значение nullptr
2855   Возвращает false
2856 Иначе
2856   Если (isChild(iter))
2857     Записывает в child значение &getChild(iter)
2858     Возвращает true
2860 Объявляет — const Tile& tile = getTile(iter);
2861 Записывает в child значение nullptr
2862 Записывает в value значение tile.value
2863 Записывает в active значение tile.active
2864 Возвращает true
```

<a id="sym-1876444"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConst

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2870 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConst(const Coord & xyz,const ChildNodeType * & child,ValueType & value,bool & active) const
```

AST · строки 2870–2885

```
2872 Объявляет — MapCIter iter = this->findCoord(xyz);
2873 Если (iter == mTable.end())
2874   Записывает в child значение nullptr
2875   Возвращает false
2876 Иначе
2876   Если (isChild(iter))
2877     Записывает в child значение &getChild(iter)
2878     Возвращает true
2880 Объявляет — const Tile& tile = getTile(iter);
2881 Записывает в child значение nullptr
2882 Записывает в value значение tile.value
2883 Записывает в active значение tile.active
2884 Возвращает true
```

<a id="sym-1876445"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2890 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeChild(const Coord & xyz)
```

AST · строки 2890–2893

```
2892 Возвращает this->template probeNode<ChildT>(xyz)
```

<a id="sym-1876446"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2898 · function

```
const ChildT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstChild(const Coord & xyz) const
```

AST · строки 2898–2901

```
2900 Возвращает this->template probeConstNode<ChildT>(xyz)
```

<a id="sym-1876447"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2906 · function

```
ChildT::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeLeaf(const Coord & xyz)
```

AST · строки 2906–2909

```
2908 Возвращает this->template probeNode<LeafNodeType>(xyz)
```

<a id="sym-1876448"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2914 · function

```
const typename ChildT::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstLeaf(const Coord & xyz) const
```

AST · строки 2914–2917

```
2916 Возвращает this->template probeConstNode<LeafNodeType>(xyz)
```

<a id="sym-1876449"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2923 · function

```
ChildT::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeLeafAndCache(const Coord & xyz,AccessorT & acc)
```

AST · строки 2923–2926

```
2925 Возвращает this->template probeNodeAndCache<LeafNodeType>(xyz, acc)
```

<a id="sym-1876450"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2932 · function

```
const typename ChildT::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstLeafAndCache(const Coord & xyz,AccessorT & acc) const
```

AST · строки 2932–2935

```
2934 Возвращает this->template probeConstNodeAndCache<LeafNodeType>(xyz, acc)
```

<a id="sym-1876451"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2941 · function

```
const typename ChildT::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeLeafAndCache(const Coord & xyz,AccessorT & acc) const
```

Возвращает результат this->probeConstLeafAndCache с аргументами xyz, acc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2941–2944

```
2943 Возвращает this->probeConstLeafAndCache(xyz, acc)
```

<a id="sym-1876452"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2950 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeNodeAndCache(const Coord & xyz,AccessorT & acc)
```

AST с фрагментами · строки 2950–2963

```
2952 Если ((NodeT::LEVEL == ChildT::LEVEL && !(std::is_same<NodeT, ChildT>::value)) || NodeT::LEVEL > ChildT::LEVEL)
2953   Возвращает nullptr
2954 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN MapIter iter = this->findCoord(xyz);
2956 Если (iter == mTable.end() || isTile(iter))
2956   Возвращает nullptr
2957 Объявляет — ChildT* child = &getChild(iter);
2958 Вызывает acc.insert(xyz, child)
2959 Возвращает (std::is_same<NodeT, ChildT>::value) ? reinterpret_cast<NodeT*>(child) : child->template probeNodeAndCache<NodeT>(xyz, acc)
2962 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1876453"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2969 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::probeConstNodeAndCache(const Coord & xyz,AccessorT & acc) const
```

AST с фрагментами · строки 2969–2982

```
2971 Если ((NodeT::LEVEL == ChildT::LEVEL && !(std::is_same<NodeT, ChildT>::value)) || NodeT::LEVEL > ChildT::LEVEL)
2972   Возвращает nullptr
2973 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN MapCIter iter = this->findCoord(xyz);
2975 Если (iter == mTable.end() || isTile(iter))
2975   Возвращает nullptr
2976 Объявляет — const ChildT* child = &getChild(iter);
2977 Вызывает acc.insert(xyz, child)
2978 Возвращает (std::is_same<NodeT, ChildT>::value) ? reinterpret_cast<const NodeT*>(child) : child->template probeConstNodeAndCache<NodeT>(xyz, acc)
2981 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1876454"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getTileValueUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 2990 · function

```
const typename ChildT::ValueType & openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getTileValueUnsafe(const Coord & xyz) const
```

AST · строки 2990–2996

```
2992 Объявляет — MapCIter iter = this->findCoord(xyz);
2993 Вызывает OPENVDB_ASSERT(iter != mTable.end())
2994 Вызывает OPENVDB_ASSERT(isTile(iter))
2995 Возвращает getTile(iter).value
```

<a id="sym-1876455"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getTileValueUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3001 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getTileValueUnsafe(const Coord & xyz,ValueType & value) const
```

AST · строки 3001–3009

```
3003 Объявляет — MapCIter iter = this->findCoord(xyz);
3004 Вызывает OPENVDB_ASSERT(iter != mTable.end())
3005 Вызывает OPENVDB_ASSERT(isTile(iter))
3006 Объявляет — const Tile& tile = getTile(iter);
3007 Записывает в value значение tile.value
3008 Возвращает tile.active
```

<a id="sym-1876456"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3014 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getChildUnsafe(const Coord & xyz)
```

AST · строки 3014–3020

```
3016 Объявляет — MapIter iter = this->findCoord(xyz);
3017 Вызывает OPENVDB_ASSERT(iter != mTable.end())
3018 Вызывает OPENVDB_ASSERT(isChild(iter))
3019 Возвращает &getChild(iter)
```

<a id="sym-1876457"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getConstChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3025 · function

```
const ChildT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getConstChildUnsafe(const Coord & xyz) const
```

AST · строки 3025–3031

```
3027 Объявляет — MapCIter iter = this->findCoord(xyz);
3028 Вызывает OPENVDB_ASSERT(iter != mTable.end())
3029 Вызывает OPENVDB_ASSERT(isChild(iter))
3030 Возвращает &getChild(iter)
```

<a id="sym-1876458"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getChildUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3036 · function

```
const ChildT * openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getChildUnsafe(const Coord & xyz) const
```

Возвращает результат this->getConstChildUnsafe с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3036–3039

```
3038 Возвращает this->getConstChildUnsafe(xyz)
```

<a id="sym-1876459"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3048 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getNodes(ArrayT & array)
```

AST с фрагментами · строки 3048–3071

```
3050 Операция — using NodePtr = typename ArrayT::value_type;
3051 Операция — static_assert(std::is_pointer<NodePtr>::value, "argument to getNodes() must be a pointer array");
3053 Операция — using NodeType = typename std::remove_pointer<NodePtr>::type;
3054 Операция — using NonConstNodeType = typename std::remove_const<NodeType>::type;
3055 Операция — static_assert(NodeChainType::template Contains<NonConstNodeType>, "can't extract non-const nodes from a const tree");
3057 Операция — using ArrayChildT = typename std::conditional< std::is_const<NodeType>::value, const ChildT, ChildT>::type;
3060 Цикл — for (MapIter iter=mTable.begin(); iter!=mTable.end(); ++iter)
3061   Если (ChildT* child = iter->second.child)
3062     Вложенное определение — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN
3065     Операция — else { child->getNodes(array)
3068   Фрагмент с неоднозначным синтаксисом — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END }
```

<a id="sym-1876460"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3076 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::getNodes(ArrayT & array) const
```

AST с фрагментами · строки 3076–3099

```
3078 Операция — using NodePtr = typename ArrayT::value_type;
3079 Операция — static_assert(std::is_pointer<NodePtr>::value, "argument to getNodes() must be a pointer array");
3081 Операция — using NodeType = typename std::remove_pointer<NodePtr>::type;
3082 Операция — static_assert(std::is_const<NodeType>::value, "argument to getNodes() must be an array of const node pointers");
3084 Операция — using NonConstNodeType = typename std::remove_const<NodeType>::type;
3085 Операция — static_assert(NodeChainType::template Contains<NonConstNodeType>, "can't extract non-const nodes from a const tree");
3088 Цикл — for (MapCIter iter=mTable.begin(); iter!=mTable.end(); ++iter)
3089   Если (const ChildNodeType *child = iter->second.child)
3090     Вложенное определение — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN
3093     Операция — else { child->getNodes(array)
3096   Фрагмент с неоднозначным синтаксисом — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END }
```

<a id="sym-1876461"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::stealNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3106 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::stealNodes(ArrayT & array,const ValueType & value,bool state)
```

AST с фрагментами · строки 3106–3129

```
3108 Операция — using NodePtr = typename ArrayT::value_type;
3109 Операция — static_assert(std::is_pointer<NodePtr>::value, "argument to stealNodes() must be a pointer array");
3111 Операция — using NodeType = typename std::remove_pointer<NodePtr>::type;
3112 Операция — using NonConstNodeType = typename std::remove_const<NodeType>::type;
3113 Операция — static_assert(NodeChainType::template Contains<NonConstNodeType>, "can't extract non-const nodes from a const tree");
3115 Операция — using ArrayChildT = typename std::conditional< std::is_const<NodeType>::value, const ChildT, ChildT>::type;
3118 Цикл — for (MapIter iter=mTable.begin(); iter!=mTable.end(); ++iter)
3119   Если (ChildT* child = iter->second.child)
3120     Вложенное определение — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN
3123     Операция — else { child->stealNodes(array, value, state)
3126   Фрагмент с неоднозначным синтаксисом — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END }
```

<a id="sym-1876462"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3138 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::merge(RootNode & other)
```

AST с фрагментами · строки 3138–3241

```
3140 Вложенное определение — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN
3238 Вызывает other.clear()
3240 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1876463"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::topologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3250 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::topologyUnion(const RootNode<OtherChildType> & other,const bool preserveTiles)
```

AST · строки 3250–3283

```
3252 Операция — using OtherRootT = RootNode<OtherChildType>;
3253 Операция — using OtherCIterT = typename OtherRootT::MapCIter;
3255 Вызывает enforceSameConfiguration(other)
3257 Цикл — for (OtherCIterT i = other.mTable.begin(), e = other.mTable.end(); i != e; ++i)
3258   Объявляет — MapIter j = mTable.find(i->first);
3259   Если (other.isChild(i))
3260     Если (j == mTable.end())
3261       Вызывает mTable.emplace(i->first, *(new ChildT(other.getChild(i), mBackground, TopologyCopy())))
3263     Иначе
3263       Если (this->isChild(j))
3264         Вызывает this->getChild(j).topologyUnion(other.getChild(i), preserveTiles)
3265       Иначе
3266         Если (!preserveTiles || this->isTileOff(j))
3267           Объявляет — ChildT* child = new ChildT( other.getChild(i), this->getTile(j).value, TopologyCopy());
3269           Если (this->isTileOn(j))
3269             Вызывает child->setValuesOn()
3270           Вызывает this->setChild(j, *child)
3273   Иначе
3273     Если (other.isTileOn(i))
3274       Если (j == mTable.end())
3275         Вызывает mTable.emplace(i->first, Tile(mBackground, true))
3276       Иначе
3276         Если (this->isChild(j))
3277           Вызывает this->getChild(j).setValuesOn()
3278         Иначе
3278           Если (this->isTileOff(j))
3279             Вызывает this->setTile(j, Tile(this->getTile(j).value, true))
```

<a id="sym-1876464"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::topologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3288 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::topologyIntersection(const RootNode<OtherChildType> & other)
```

AST · строки 3288–3319

```
3290 Операция — using OtherRootT = RootNode<OtherChildType>;
3291 Операция — using OtherCIterT = typename OtherRootT::MapCIter;
3293 Вызывает enforceSameConfiguration(other)
3295 Объявляет — std::set<Coord> tmp;
3296 Цикл — for (MapIter i = mTable.begin(), e = mTable.end(); i != e; ++i)
3297   Объявляет — OtherCIterT j = other.mTable.find(i->first);
3298   Если (this->isChild(i))
3299     Если (j == other.mTable.end() || other.isTileOff(j))
3300       Вызывает tmp.insert(i->first)
3301     Иначе
3301       Если (other.isChild(j))
3302         Вызывает this->getChild(i).topologyIntersection(other.getChild(j), mBackground)
3304   Иначе
3304     Если (this->isTileOn(i))
3305       Если (j == other.mTable.end() || other.isTileOff(j))
3306         Вызывает this->setTile(i, Tile(this->getTile(i).value, false))
3307       Иначе
3307         Если (other.isChild(j))
3308           Объявляет — ChildT* child = new ChildT(other.getChild(j), this->getTile(i).value, TopologyCopy());
3310           Вызывает this->setChild(i, *child)
3314 Цикл — for (std::set<Coord>::iterator i = tmp.begin(), e = tmp.end(); i != e; ++i)
3315   Объявляет — MapIter it = this->findCoord(*i);
3316   Вызывает setTile(it, Tile())
3317   Вызывает mTable.erase(it)
```

<a id="sym-1876465"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::topologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3324 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::topologyDifference(const RootNode<OtherChildType> & other)
```

AST · строки 3324–3355

```
3326 Операция — using OtherRootT = RootNode<OtherChildType>;
3327 Операция — using OtherCIterT = typename OtherRootT::MapCIter;
3329 Вызывает enforceSameConfiguration(other)
3331 Цикл — for (OtherCIterT i = other.mTable.begin(), e = other.mTable.end(); i != e; ++i)
3332   Объявляет — MapIter j = mTable.find(i->first);
3333   Если (other.isChild(i))
3334     Если (j == mTable.end() || this->isTileOff(j))
3336     Иначе
3336       Если (this->isChild(j))
3337         Вызывает this->getChild(j).topologyDifference(other.getChild(i), mBackground)
3338       Иначе
3338         Если (this->isTileOn(j))
3340           Объявляет — ChildT* child = new ChildT(j->first, this->getTile(j).value, true);
3341           Вызывает child->topologyDifference(other.getChild(i), mBackground)
3342           Вызывает this->setChild(j, *child)
3344   Иначе
3344     Если (other.isTileOn(i))
3345       Если (j == mTable.end() || this->isTileOff(j))
3347       Иначе
3347         Если (this->isChild(j))
3348           Вызывает setTile(j, Tile())
3349           Вызывает mTable.erase(j)
3350         Иначе
3350           Если (this->isTileOn(j))
3351             Вызывает this->setTile(j, Tile(this->getTile(j).value, false))
```

<a id="sym-1876466"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3363 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::combine(RootNode & other,CombineOp & op,bool prune)
```

AST · строки 3363–3412

```
3365 Объявляет — CombineArgs<ValueType> args;
3367 Объявляет — CoordSet keys;
3368 Вызывает this->insertKeys(keys)
3369 Вызывает other.insertKeys(keys)
3371 Цикл — for (CoordSetCIter i = keys.begin(), e = keys.end(); i != e; ++i)
3372   Объявляет — MapIter iter = findOrAddCoord(*i), otherIter = other.findOrAddCoord(*i);
3373   Если (isTile(iter) && isTile(otherIter))
3376     Вызывает op(args.setARef(getTile(iter).value) .setAIsActive(isTileOn(iter)) .setBRef(getTile(otherIter).value) .setBIsActive(isTileOn(otherIter)))
3380     Вызывает setTile(iter, Tile(args.result(), args.resultIsActive()))
3382   Иначе
3382     Если (isChild(iter) && isTile(otherIter))
3384       Объявляет — ChildT& child = getChild(iter);
3385       Вызывает child.combine(getTile(otherIter).value, isTileOn(otherIter), op)
3387     Иначе
3387       Если (isTile(iter) && isChild(otherIter))
3391         Объявляет — SwappedCombineOp<ValueType, CombineOp> swappedOp(op);
3392         Объявляет — ChildT& child = getChild(otherIter);
3393         Вызывает child.combine(getTile(iter).value, isTileOn(iter), swappedOp)
3396         Вызывает setChild(iter, stealChild(otherIter, Tile()))
3398       Иначе
3400         Объявляет — ChildT &child = getChild(iter), &otherChild = getChild(otherIter);
3401         Вызывает child.combine(otherChild, op)
3403   Если (prune && isChild(iter))
3403     Вызывает getChild(iter).prune()
3407 Вызывает op(args.setARef(mBackground).setBRef(other.mBackground))
3408 Записывает в mBackground значение args.result()
3411 Вызывает other.clear()
```

<a id="sym-1876467"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNodeCombineHelper::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3423 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNodeCombineHelper::combine2(RootT & self,const RootT &,const OtherRootT & other1,CombineOp &,bool)
```

AST · строки 3423–3438

```
3428 Вызывает self.enforceSameConfiguration(other1)
3429 Вызывает self.enforceCompatibleValueTypes(other1)
3431 Объявляет — std::ostringstream ostr;
3435 Операция — ostr << "cannot combine a " << typeNameAsString<OtherRootT>() << " into a " << typeNameAsString<RootT>()
3437 Вызывает OPENVDB_THROW(TypeError, ostr.str())
```

<a id="sym-1876468"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNodeCombineHelper::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3445 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNodeCombineHelper::combine2(RootT & self,const RootT & other0,const OtherRootT & other1,CombineOp & op,bool prune)
```

Передаёт управление self.doCombine2 с аргументами other0, other1, op, prune. Сам вызов записан как отдельная инструкция.

AST · строки 3445–3449

```
3448 Вызывает self.doCombine2(other0, other1, op, prune)
```

<a id="sym-1876469"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3456 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::combine2(const RootNode & other0,const OtherRootNode & other1,CombineOp & op,bool prune)
```

AST · строки 3456–3464

```
3459 Операция — using OtherValueType = typename OtherRootNode::ValueType;
3460 Объявляет — static const bool compatible = (SameConfiguration<OtherRootNode>::value && CanConvertType</*from=*/OtherValueType, /*to=*/ValueType>::value);
3462 Вызывает RootNodeCombineHelper<CombineOp, RootNode, OtherRootNode, compatible>::combine2( *this, other0, other1, op, prune)
```

<a id="sym-1876470"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::RootNode::doCombine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/RootNode.h, строка 3470 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::RootNode::doCombine2(const RootNode & other0,const OtherRootNode & other1,CombineOp & op,bool prune)
```

AST · строки 3470–3532

```
3473 Вызывает enforceSameConfiguration(other1)
3475 Операция — using OtherValueT = typename OtherRootNode::ValueType;
3476 Операция — using OtherTileT = typename OtherRootNode::Tile;
3477 Операция — using OtherNodeStructT = typename OtherRootNode::NodeStruct;
3478 Операция — using OtherMapCIterT = typename OtherRootNode::MapCIter;
3480 Объявляет — CombineArgs<ValueType, OtherValueT> args;
3482 Объявляет — CoordSet keys;
3483 Вызывает other0.insertKeys(keys)
3484 Вызывает other1.insertKeys(keys)
3486 Объявляет — const NodeStruct bg0(Tile(other0.mBackground, /*active=*/false));
3487 Объявляет — const OtherNodeStructT bg1(OtherTileT(other1.mBackground, /*active=*/false));
3489 Цикл — for (CoordSetCIter i = keys.begin(), e = keys.end(); i != e; ++i)
3490   Объявляет — MapIter thisIter = this->findOrAddCoord(*i);
3491   Объявляет — MapCIter iter0 = other0.findKey(*i);
3492   Объявляет — OtherMapCIterT iter1 = other1.findKey(*i);
3493   Объявляет — const NodeStruct& ns0 = (iter0 != other0.mTable.end()) ? iter0->second : bg0;
3494   Объявляет — const OtherNodeStructT& ns1 = (iter1 != other1.mTable.end()) ? iter1->second : bg1;
3495   Если (ns0.isTile() && ns1.isTile())
3498     Вызывает op(args.setARef(ns0.tile.value) .setAIsActive(ns0.isTileOn()) .setBRef(ns1.tile.value) .setBIsActive(ns1.isTileOn()))
3502     Вызывает setTile(thisIter, Tile(args.result(), args.resultIsActive()))
3503   Иначе
3504     Если (!isChild(thisIter))
3506       Объявляет — const Coord& childOrigin = ns0.isChild() ? ns0.child->origin() : ns1.child->origin();
3508       Вызывает setChild(thisIter, *(new ChildT(childOrigin, getTile(thisIter).value)))
3510     Объявляет — ChildT& child = getChild(thisIter);
3512     Если (ns0.isTile())
3515       Вызывает child.combine2(ns0.tile.value, *ns1.child, ns0.isTileOn(), op)
3516     Иначе
3516       Если (ns1.isTile())
3519         Вызывает child.combine2(*ns0.child, ns1.tile.value, ns1.isTileOn(), op)
3520       Иначе
3523         Вызывает child.combine2(*ns0.child, *ns1.child, op)
3526   Если (prune && isChild(thisIter))
3526     Вызывает getChild(thisIter).prune()
3530 Вызывает op(args.setARef(other0.mBackground).setBRef(other1.mBackground))
3531 Записывает в mBackground значение args.result()
```

<a id="sym-1876471"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::TreeBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 43 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::TreeBase()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1876472"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::TreeBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 44 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::TreeBase(const TreeBase &)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1876473"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 45 · prototype

```
TreeBase & openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::operator =(const TreeBase &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1876474"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::~TreeBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 46 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::~TreeBase()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1876475"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 49 · prototype

```
const Name & openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::type() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876476"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::valueType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 52 · prototype

```
Name openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::valueType() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876477"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::isType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 56 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::isType() const
```

AST · строки 56–56

```
56 Возвращает (this->type() == TreeType::treeType())
```

<a id="sym-1876478"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 59 · prototype

```
TreeBase::Ptr openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::copy() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876479"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::getBackgroundValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 66 · function

```
Metadata::Ptr openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::getBackgroundValue() const
```

Возвращает результат Metadata::Ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает Metadata::Ptr()
```

<a id="sym-1876480"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::evalLeafBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 75 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::evalLeafBoundingBox(CoordBBox & bbox) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876481"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::evalLeafDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 80 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::evalLeafDim(Coord & dim) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876482"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::evalActiveVoxelBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 89 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::evalActiveVoxelBoundingBox(CoordBBox & bbox) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876483"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::evalActiveVoxelDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 94 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::evalActiveVoxelDim(Coord & dim) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876484"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::getIndexRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 96 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::getIndexRange(CoordBBox & bbox) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876485"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::clipUnallocatedNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 103 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::clipUnallocatedNodes()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876486"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::unallocatedLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 106 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::unallocatedLeafCount() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876487"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::unallocatedLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 108 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::unallocatedLeafCount() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876488"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::treeDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 118 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::treeDepth() const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876489"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::leafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 121 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::leafCount() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876490"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::leafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 123 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::leafCount() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876491"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 129 · prototype

```
std::vector<Index64> openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::nodeCount() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876492"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 131 · prototype

```
std::vector<Index32> openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::nodeCount() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876493"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::nonLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 135 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::nonLeafCount() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876494"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::nonLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 137 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::nonLeafCount() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876495"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::activeLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 140 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::activeLeafVoxelCount() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876496"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::inactiveLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 142 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::inactiveLeafVoxelCount() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876497"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::activeVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 144 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::activeVoxelCount() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876498"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::inactiveVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 146 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::inactiveVoxelCount() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876499"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::activeTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 148 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::activeTileCount() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876500"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 151 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::memUsage() const
```

AST · строки 151–151

```
151 Возвращает 0
```

<a id="sym-1876501"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 160 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::readTopology(std::istream &,bool saveFloatAsHalf=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876650)

Комментарий исходника

```

I/O methods

@brief Read the tree topology from a stream.

This will read the tree structure and tile values, but not voxel data.
```

<a id="sym-1876502"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 164 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::writeTopology(std::ostream &,bool saveFloatAsHalf=false) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876651)

Комментарий исходника

```
@brief Write the tree topology to a stream.

This will write the tree structure and tile values, but not voxel data.
```

<a id="sym-1876503"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 167 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::readBuffers(std::istream &,bool saveFloatAsHalf=false)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876504"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 169 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::readBuffers(std::istream &,const CoordBBox &,bool saveFloatAsHalf=false)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876505"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::readNonresidentBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 175 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::readNonresidentBuffers() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876506"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 177 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::writeBuffers(std::ostream &,bool saveFloatAsHalf=false) const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876507"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 186 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::print(std::ostream & os=std::cout,int verboseLevel=1) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876652)

Комментарий исходника

```
@brief Print statistics, memory usage and other information about this tree.
@param os            a stream to which to write textual information
@param verboseLevel  1: print tree configuration only;
2: include node and voxel statistics;
3: include memory usage;
4: include minimum and maximum voxel values
@warning @a verboseLevel 4 forces loading of any unallocated nodes.
```

<a id="sym-1876508"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::Tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 224 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::Tree::Tree()
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-1876509"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 226 · prototype

```
Tree & openvdb::OPENVDB_VERSION_NAME::tree::Tree::operator =(const Tree &)
```

Явное объявление · строки 226–226

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1876510"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::Tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 229 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::Tree::Tree(const Tree & other)
```

AST · строки 229–231

```
229 Инициализирует — : TreeBase(other), mRoot(other.mRoot)
230 Пустое тело функции.
```

<a id="sym-1876511"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::Tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 240 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::Tree::Tree(const Tree<OtherRootType> & other)
```

AST · строки 240–242

```
240 Инициализирует — : TreeBase(other), mRoot(other.root())
241 Пустое тело функции.
```

<a id="sym-1876512"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::Tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 255 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::Tree::Tree(const OtherTreeType & other,const ValueType & inactiveValue,const ValueType & activeValue,TopologyCopy)
```

AST · строки 255–262

```
258 Инициализирует — : TreeBase(other), mRoot(other.root(), inactiveValue, activeValue, TopologyCopy())
261 Пустое тело функции.
```

<a id="sym-1876513"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::Tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 276 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::Tree::Tree(const OtherTreeType & other,const ValueType & background,TopologyCopy)
```

AST · строки 276–280

```
276 Инициализирует — : TreeBase(other), mRoot(other.root(), background, TopologyCopy())
279 Пустое тело функции.
```

<a id="sym-1876514"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::Tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 283 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::Tree::Tree(const ValueType & background)
```

AST · строки 283–283

```
283 Инициализирует — : mRoot(background)
283 Пустое тело функции.
```

<a id="sym-1876515"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::~Tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 285 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::Tree::~Tree()
```

AST · строки 285–285

```
285 Вызывает this->clear()
285 Вызывает releaseAllAccessors()
```

<a id="sym-1876516"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 288 · function

```
TreeBase::Ptr openvdb::OPENVDB_VERSION_NAME::tree::Tree::copy() const
```

AST · строки 288–288

```
288 Возвращает TreeBase::Ptr(new Tree(*this))
```

<a id="sym-1876517"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::valueType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 291 · function

```
Name openvdb::OPENVDB_VERSION_NAME::tree::Tree::valueType() const
```

AST · строки 291–291

```
291 Возвращает typeNameAsString<ValueType>()
```

<a id="sym-1876518"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::treeType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 294 · prototype

```
const Name & openvdb::OPENVDB_VERSION_NAME::tree::Tree::treeType()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876735)

Комментарий исходника

```
Return the name of this type of tree.
```

<a id="sym-1876519"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 296 · function

```
const Name & openvdb::OPENVDB_VERSION_NAME::tree::Tree::type() const
```

Возвращает результат this->treeType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 296–296

```
296 Возвращает this->treeType()
```

<a id="sym-1876520"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 298 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::operator ==(const Tree &) const
```

Передаёт управление OPENVDB_THROW с аргументами NotImplementedError, "". Сам вызов записан как отдельная инструкция.

AST · строки 298–298

```
298 Вызывает OPENVDB_THROW(NotImplementedError, "")
```

<a id="sym-1876521"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 299 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::operator !=(const Tree &) const
```

Передаёт управление OPENVDB_THROW с аргументами NotImplementedError, "". Сам вызов записан как отдельная инструкция.

AST · строки 299–299

```
299 Вызывает OPENVDB_THROW(NotImplementedError, "")
```

<a id="sym-1876522"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 303 · function

```
RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::Tree::root()
```

Границы Ctags · строки 303–303

```
303 Возвращает mRoot
```

<a id="sym-1876523"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::root

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 304 · function

```
const RootNodeType & openvdb::OPENVDB_VERSION_NAME::tree::Tree::root() const
```

Границы Ctags · строки 304–304

```
304 Возвращает mRoot
```

<a id="sym-1876524"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::hasSameTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 314 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::hasSameTopology(const Tree<OtherRootNodeType> & other) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876737)

Комментарий исходника

```

Tree methods

@brief Return @c true if the given tree has the same node and active value
topology as this tree, whether or not it has the same @c ValueType.
```

<a id="sym-1876525"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalLeafBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 316 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalLeafBoundingBox(CoordBBox & bbox) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876738)

<a id="sym-1876526"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalActiveVoxelBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 317 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalActiveVoxelBoundingBox(CoordBBox & bbox) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876739)

<a id="sym-1876527"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalActiveVoxelDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 318 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalActiveVoxelDim(Coord & dim) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876740)

<a id="sym-1876528"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalLeafDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 319 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalLeafDim(Coord & dim) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876741)

<a id="sym-1876529"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getNodeLog2Dims

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 324 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::getNodeLog2Dims(std::vector<Index> & dims)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876742)

Комментарий исходника

```
@brief Traverse the type hierarchy of nodes, and return, in @a dims, a list
of the Log2Dims of nodes in order from RootNode to LeafNode.
@note Because RootNodes are resizable, the RootNode Log2Dim is 0 for all trees.
```

<a id="sym-1876530"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 333 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::readTopology(std::istream &,bool saveFloatAsHalf=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876671)

Комментарий исходника

```

I/O methods

@brief Read the tree topology from a stream.

This will read the tree structure and tile values, but not voxel data.
```

<a id="sym-1876531"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 337 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::writeTopology(std::ostream &,bool saveFloatAsHalf=false) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876672)

Комментарий исходника

```
@brief Write the tree topology to a stream.

This will write the tree structure and tile values, but not voxel data.
```

<a id="sym-1876532"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 339 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::readBuffers(std::istream &,bool saveFloatAsHalf=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876673)

Комментарий исходника

```
Read all data buffers for this tree.
```

<a id="sym-1876533"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 341 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::readBuffers(std::istream &,const CoordBBox &,bool saveFloatAsHalf=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876674)

Комментарий исходника

```
Read all of this tree's data buffers that intersect the given bounding box.
```

<a id="sym-1876534"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::readNonresidentBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 347 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::readNonresidentBuffers() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876675)

Комментарий исходника

```
@brief Read all of this tree's data buffers that are not yet resident in memory
(because delayed loading is in effect).
@details If this tree was read from a memory-mapped file, this operation
disconnects the tree from the file.
@sa clipUnallocatedNodes, io::File::open, io::MappedFile
```

<a id="sym-1876535"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 349 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::writeBuffers(std::ostream &,bool saveFloatAsHalf=false) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876676)

Комментарий исходника

```
Write out all data buffers for this tree.
```

<a id="sym-1876536"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 351 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::print(std::ostream & os=std::cout,int verboseLevel=1) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876743)

<a id="sym-1876537"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::treeDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 360 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::Tree::treeDepth() const
```

AST · строки 360–360

```
360 Возвращает DEPTH
```

<a id="sym-1876538"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::leafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 363 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::Tree::leafCount() const
```

Возвращает результат mRoot.leafCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–363

```
363 Возвращает mRoot.leafCount()
```

<a id="sym-1876539"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::leafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 365 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::Tree::leafCount() const
```

AST · строки 365–365

```
365 Возвращает static_cast<Index32>(mRoot.leafCount())
```

<a id="sym-1876540"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 371 · function

```
std::vector<Index64> openvdb::OPENVDB_VERSION_NAME::tree::Tree::nodeCount() const
```

AST · строки 371–376

```
373 Объявляет — std::vector<Index64> vec(DEPTH, 0);
374 Вызывает mRoot.nodeCount( vec )
375 Возвращает vec
```

<a id="sym-1876541"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::nodeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 378 · function

```
std::vector<Index32> openvdb::OPENVDB_VERSION_NAME::tree::Tree::nodeCount() const
```

AST с фрагментами · строки 378–385

```
380 Объявляет — std::vector<Index32> vec(DEPTH, 0);
381 Объявляет — OPENVDB_NO_DEPRECATION_WARNING_BEGIN mRoot.nodeCount( vec );
383 Объявляет — OPENVDB_NO_DEPRECATION_WARNING_END return vec;
```

<a id="sym-1876542"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::nonLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 389 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::Tree::nonLeafCount() const
```

Возвращает результат mRoot.nonLeafCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–389

```
389 Возвращает mRoot.nonLeafCount()
```

<a id="sym-1876543"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::nonLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 391 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::Tree::nonLeafCount() const
```

AST · строки 391–391

```
391 Возвращает static_cast<Index32>(mRoot.nonLeafCount())
```

<a id="sym-1876544"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::activeLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 394 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::Tree::activeLeafVoxelCount() const
```

Возвращает результат tools::countActiveLeafVoxels с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–394

```
394 Возвращает tools::countActiveLeafVoxels(*this)
```

<a id="sym-1876545"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::inactiveLeafVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 396 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::Tree::inactiveLeafVoxelCount() const
```

Возвращает результат tools::countInactiveLeafVoxels с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–396

```
396 Возвращает tools::countInactiveLeafVoxels(*this)
```

<a id="sym-1876546"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::activeVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 398 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::Tree::activeVoxelCount() const
```

Возвращает результат tools::countActiveVoxels с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–398

```
398 Возвращает tools::countActiveVoxels(*this)
```

<a id="sym-1876547"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::inactiveVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 400 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::Tree::inactiveVoxelCount() const
```

Возвращает результат tools::countInactiveVoxels с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–400

```
400 Возвращает tools::countInactiveVoxels(*this)
```

<a id="sym-1876548"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::activeTileCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 402 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::Tree::activeTileCount() const
```

Возвращает результат tools::countActiveTiles с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–402

```
402 Возвращает tools::countActiveTiles(*this)
```

<a id="sym-1876549"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 404 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::Tree::memUsage() const
```

Возвращает результат tools::memUsage с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–404

```
404 Возвращает tools::memUsage(*this)
```

<a id="sym-1876550"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 411 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::Tree::getValue(const Coord & xyz) const
```

Комментарий исходника

```

Voxel access methods (using signed indexing)

Return the value of the voxel at the given coordinates.
```

<a id="sym-1876551"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 414 · prototype

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::Tree::getValue(const Coord & xyz,AccessT &) const
```

Комментарий исходника

```
@brief Return the value of the voxel at the given coordinates
and update the given accessor's node cache.
```

<a id="sym-1876552"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getValueDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 419 · prototype

```
int openvdb::OPENVDB_VERSION_NAME::tree::Tree::getValueDepth(const Coord & xyz) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876693)

Комментарий исходника

```
@brief Return the tree depth (0 = root) at which the value of voxel (x, y, z) resides.
@details If (x, y, z) isn't explicitly represented in the tree (i.e., it is
implicitly a background voxel), return -1.
```

<a id="sym-1876553"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 422 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setActiveState(const Coord & xyz,bool on)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876696)

Комментарий исходника

```
Set the active state of the voxel at the given coordinates but don't change its value.
```

<a id="sym-1876554"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 424 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOnly(const Coord & xyz,const ValueType & value)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876698)

Комментарий исходника

```
Set the value of the voxel at the given coordinates but don't change its active state.
```

<a id="sym-1876555"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 426 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOn(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876700)

Комментарий исходника

```
Mark the voxel at the given coordinates as active but don't change its value.
```

<a id="sym-1876556"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 428 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOn(const Coord & xyz,const ValueType & value)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876701)

Комментарий исходника

```
Set the value of the voxel at the given coordinates and mark the voxel as active.
```

<a id="sym-1876557"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 430 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValue(const Coord & xyz,const ValueType & value)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876697)

Комментарий исходника

```
Set the value of the voxel at the given coordinates and mark the voxel as active.
```

<a id="sym-1876558"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 433 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValue(const Coord & xyz,const ValueType & value,AccessT &)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876699)

Комментарий исходника

```
@brief Set the value of the voxel at the given coordinates, mark the voxel as active,
and update the given accessor's node cache.
```

<a id="sym-1876559"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 435 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOff(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876694)

Комментарий исходника

```
Mark the voxel at the given coordinates as inactive but don't change its value.
```

<a id="sym-1876560"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 437 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOff(const Coord & xyz,const ValueType & value)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876695)

Комментарий исходника

```
Set the value of the voxel at the given coordinates and mark the voxel as inactive.
```

<a id="sym-1876561"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 458 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::modifyValue(const Coord & xyz,const ModifyOp & op)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876702)

Комментарий исходника

```
@brief Apply a functor to the value of the voxel at the given coordinates
and mark the voxel as active.
@details Provided that the functor can be inlined, this is typically
significantly faster than calling getValue() followed by setValueOn().
@param xyz  the coordinates of a voxel whose value is to be modified
@param op   a functor of the form <tt>void op(ValueType&) const</tt> that modifies
its argument in place
@par Example:
@code
Coord xyz(1, 0, -2);
// Multiply the value of a voxel by a constant and mark the voxel as active.
floatTree.modifyValue(xyz, [](float& f) { f *= 0.25; }); // C++11
// Set the value of a voxel to the maximum of its current value and 0.25,
// and mark the voxel as active.
floatTree.modifyValue(xyz, [](float& f) { f = std::max(f, 0.25f); }); // C++11
@endcode
@note The functor is not guaranteed to be called only once.
@see tools::foreach()
```

<a id="sym-1876562"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::modifyValueAndActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 480 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::modifyValueAndActiveState(const Coord & xyz,const ModifyOp & op)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876703)

Комментарий исходника

```
@brief Apply a functor to the voxel at the given coordinates.
@details Provided that the functor can be inlined, this is typically
significantly faster than calling getValue() followed by setValue().
@param xyz  the coordinates of a voxel to be modified
@param op   a functor of the form <tt>void op(ValueType&, bool&) const</tt> that
modifies its arguments, a voxel's value and active state, in place
@par Example:
@code
Coord xyz(1, 0, -2);
// Multiply the value of a voxel by a constant and mark the voxel as inactive.
floatTree.modifyValueAndActiveState(xyz,
[](float& f, bool& b) { f *= 0.25; b = false; }); // C++11
// Set the value of a voxel to the maximum of its current value and 0.25,
// but don't change the voxel's active state.
floatTree.modifyValueAndActiveState(xyz,
[](float& f, bool&) { f = std::max(f, 0.25f); }); // C++11
@endcode
@note The functor is not guaranteed to be called only once.
@see tools::foreach()
```

<a id="sym-1876563"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 484 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeValue(const Coord & xyz,ValueType & value) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876704)

Комментарий исходника

```
@brief Get the value of the voxel at the given coordinates.
@return @c true if the value is active.
```

<a id="sym-1876564"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 487 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::isValueOn(const Coord & xyz) const
```

Возвращает результат mRoot.isValueOn с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–487

```
487 Возвращает mRoot.isValueOn(xyz)
```

<a id="sym-1876565"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::isValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 489 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::isValueOff(const Coord & xyz) const
```

AST · строки 489–489

```
489 Возвращает !this->isValueOn(xyz)
```

<a id="sym-1876566"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::hasActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 491 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::hasActiveTiles() const
```

Возвращает результат mRoot.hasActiveTiles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–491

```
491 Возвращает mRoot.hasActiveTiles()
```

<a id="sym-1876567"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 494 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::clip(const CoordBBox &)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876713)

Комментарий исходника

```
Set all voxels that lie outside the given axis-aligned box to the background.
```

<a id="sym-1876568"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::clipUnallocatedNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 500 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::clipUnallocatedNodes()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876714)

Комментарий исходника

```
@brief Replace with background tiles any nodes whose voxel buffers
have not yet been allocated.
@details Typically, unallocated nodes are leaf nodes whose voxel buffers
are not yet resident in memory because delayed loading is in effect.
@sa readNonresidentBuffers, io::File::open
```

<a id="sym-1876569"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::unallocatedLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 504 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::Tree::unallocatedLeafCount() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876715)

<a id="sym-1876570"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::unallocatedLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 506 · prototype

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::Tree::unallocatedLeafCount() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876716)

<a id="sym-1876571"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::sparseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 518 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::sparseFill(const CoordBBox & bbox,const ValueType & value,bool active=true)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876717)

Комментарий исходника

```
@{
@brief Set all voxels within a given axis-aligned box to a constant value.
@param bbox    inclusive coordinates of opposite corners of an axis-aligned box
@param value   the value to which to set voxels within the box
@param active  if true, mark voxels within the box as active,
otherwise mark them as inactive
@note This operation generates a sparse, but not always optimally sparse,
representation of the filled box. Follow fill operations with a prune()
operation for optimal sparseness.
```

<a id="sym-1876572"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 519 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::fill(const CoordBBox & bbox,const ValueType & value,bool active=true)
```

Передаёт управление this->sparseFill с аргументами bbox, value, active. Сам вызов записан как отдельная инструкция.

AST · строки 519–522

```
521 Вызывает this->sparseFill(bbox, value, active)
```

<a id="sym-1876573"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::denseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 532 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::denseFill(const CoordBBox & bbox,const ValueType & value,bool active=true)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876718)

Комментарий исходника

```
@brief Set all voxels within a given axis-aligned box to a constant value
and ensure that those voxels are all represented at the leaf level.
@param bbox    inclusive coordinates of opposite corners of an axis-aligned box.
@param value   the value to which to set voxels within the box.
@param active  if true, mark voxels within the box as active,
otherwise mark them as inactive.
@sa voxelizeActiveTiles()
```

<a id="sym-1876574"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::voxelizeActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 542 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::voxelizeActiveTiles(bool threaded=true)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876719)

Комментарий исходника

```
@brief Densify active tiles, i.e., replace them with leaf-level active voxels.

@param threaded if true, this operation is multi-threaded (over the internal nodes).

@warning This method can explode the tree's memory footprint, especially if it
contains active tiles at the upper levels (in particular the root level)!

@sa denseFill()
```

<a id="sym-1876575"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::prune

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 548 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::prune(const ValueType & tolerance=zeroVal<ValueType> ())
```

AST · строки 548–552

```
550 Вызывает this->clearAllAccessors()
551 Вызывает mRoot.prune(tolerance)
```

<a id="sym-1876576"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::addLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 559 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::addLeaf(LeafNodeType * leaf)
```

AST · строки 559–559

```
559 Вызывает OPENVDB_ASSERT(leaf)
559 Вызывает mRoot.addLeaf(leaf)
```

<a id="sym-1876577"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 565 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::addTile(Index level,const Coord & xyz,const ValueType & value,bool active)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876705)

Комментарий исходника

```
@brief Add a tile containing voxel (x, y, z) at the specified tree level,
creating a new branch if necessary.  Delete any existing lower-level nodes
that contain (x, y, z).
@note @a level must be less than this tree's depth.
```

<a id="sym-1876578"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::stealNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 572 · prototype

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::Tree::stealNode(const Coord & xyz,const ValueType & value,bool active)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876706)

Комментарий исходника

```
@brief Return a pointer to the node of type @c NodeT that contains voxel (x, y, z)
and replace it with a tile of the specified value and state.
If no such node exists, leave the tree unchanged and return @c nullptr.
@note The caller takes ownership of the node and is responsible for deleting it.
```

<a id="sym-1876579"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::touchLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 579 · prototype

```
LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::Tree::touchLeaf(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876707)

Комментарий исходника

```
@brief Return a pointer to the leaf node that contains voxel (x, y, z).
If no such node exists, create one that preserves the values and
active states of all voxels.
@details Use this method to preallocate a static tree topology over which to
safely perform multithreaded processing.
```

<a id="sym-1876580"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 584 · prototype

```
NodeType * openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeNode(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876710)

Комментарий исходника

```
@{
@brief Return a pointer to the node of type @c NodeType that contains
voxel (x, y, z).  If no such node exists, return @c nullptr.
```

<a id="sym-1876581"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeConstNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 585 · prototype

```
const NodeType * openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeConstNode(const Coord & xyz) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876712)

Комментарий исходника

```
@{
@brief Return a pointer to the node of type @c NodeType that contains
voxel (x, y, z).  If no such node exists, return @c nullptr.
```

<a id="sym-1876582"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 586 · prototype

```
const NodeType * openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeNode(const Coord & xyz) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876711)

Комментарий исходника

```
@{
@brief Return a pointer to the node of type @c NodeType that contains
voxel (x, y, z).  If no such node exists, return @c nullptr.
```

<a id="sym-1876583"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 592 · prototype

```
LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeLeaf(const Coord & xyz)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876708)

Комментарий исходника

```
@{
@brief Return a pointer to the leaf node that contains voxel (x, y, z).
If no such node exists, return @c nullptr.
```

<a id="sym-1876584"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeConstLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 593 · prototype

```
const LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeConstLeaf(const Coord & xyz) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 594](symbols-1877.md#sym-1876585)

<a id="sym-1876585"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 594 · function

```
const LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeLeaf(const Coord & xyz) const
```

Возвращает результат this->probeConstLeaf с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–594

```
594 Возвращает this->probeConstLeaf(xyz)
```

<a id="sym-1876586"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 620 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::getNodes(ArrayT & array)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876677)

Комментарий исходника

```
@{
@brief Adds all nodes of a certain type to a container with the following API:
@code
struct ArrayT {
using value_type = ...;             // the type of node to be added to the array
void push_back(value_type nodePtr); // add a node to the array
};
@endcode
@details An example of a wrapper around a c-style array is:
@code
struct MyArray {
using value_type = LeafType*;
value_type* ptr;
MyArray(value_type* array) : ptr(array) {}
void push_back(value_type leaf) { *ptr++ = leaf; }
};
@endcode
@details An example that constructs a list of pointer to all leaf nodes is:
@code
std::vector<const LeafNodeType*> array;//most std contains have the required API
array.reserve(tree.leafCount());//this is a fast preallocation.
tree.getNodes(array);
@endcode
```

<a id="sym-1876587"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 621 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::getNodes(ArrayT & array) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876678)

Комментарий исходника

```
@{
@brief Adds all nodes of a certain type to a container with the following API:
@code
struct ArrayT {
using value_type = ...;             // the type of node to be added to the array
void push_back(value_type nodePtr); // add a node to the array
};
@endcode
@details An example of a wrapper around a c-style array is:
@code
struct MyArray {
using value_type = LeafType*;
value_type* ptr;
MyArray(value_type* array) : ptr(array) {}
void push_back(value_type leaf) { *ptr++ = leaf; }
};
@endcode
@details An example that constructs a list of pointer to all leaf nodes is:
@code
std::vector<const LeafNodeType*> array;//most std contains have the required API
array.reserve(tree.leafCount());//this is a fast preallocation.
tree.getNodes(array);
@endcode
```

<a id="sym-1876588"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::stealNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 648 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::stealNodes(ArrayT & array)
```

AST · строки 648–648

```
648 Вызывает this->clearAllAccessors()
648 Вызывает mRoot.stealNodes(array)
```

<a id="sym-1876589"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::stealNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 650 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::stealNodes(ArrayT & array,const ValueType & value,bool state)
```

AST · строки 650–654

```
652 Вызывает this->clearAllAccessors()
653 Вызывает mRoot.stealNodes(array, value, state)
```

<a id="sym-1876590"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 661 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::empty() const
```

Возвращает результат mRoot.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–661

```
661 Возвращает mRoot.empty()
```

<a id="sym-1876591"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 664 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::clear()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876679)

Комментарий исходника

```
Remove all tiles from this tree and all nodes other than the root node.
```

<a id="sym-1876592"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 669 · prototype

```
Accessor openvdb::OPENVDB_VERSION_NAME::tree::Tree::getAccessor()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876680)

Комментарий исходника

```
@brief Return an accessor that provides random read and write access
to this tree's voxels.
@details The accessor is safe in the sense that it is registered with this tree.
```

<a id="sym-1876593"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getUnsafeAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 677 · prototype

```
UnsafeAccessor openvdb::OPENVDB_VERSION_NAME::tree::Tree::getUnsafeAccessor()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876681)

Комментарий исходника

```
@brief Return an unsafe accessor that provides random read and write access
to this tree's voxels.
@details The accessor is unsafe in the sense that it is not registered
with this tree's tree.  In some rare cases this can give a performance advantage
over a registered accessor, but it is unsafe if the tree topology is modified.
@warning Only use this method if you're an expert and know the
risks of using an unregistered accessor (see tree/ValueAccessor.h)
```

<a id="sym-1876594"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 679 · prototype

```
ConstAccessor openvdb::OPENVDB_VERSION_NAME::tree::Tree::getAccessor() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876682)

Комментарий исходника

```
Return an accessor that provides random read-only access to this tree's voxels.
```

<a id="sym-1876595"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getConstAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 681 · prototype

```
ConstAccessor openvdb::OPENVDB_VERSION_NAME::tree::Tree::getConstAccessor() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876683)

Комментарий исходника

```
Return an accessor that provides random read-only access to this tree's voxels.
```

<a id="sym-1876596"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getConstUnsafeAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 689 · prototype

```
ConstUnsafeAccessor openvdb::OPENVDB_VERSION_NAME::tree::Tree::getConstUnsafeAccessor()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876684)

Комментарий исходника

```
@brief Return an unsafe accessor that provides random read-only access
to this tree's voxels.
@details The accessor is unsafe in the sense that it is not registered
with this tree.  In some rare cases this can give a performance advantage
over a registered accessor, but it is unsafe if the tree topology is modified.
@warning Only use this method if you're an expert and know the
risks of using an unregistered accessor (see tree/ValueAccessor.h)
```

<a id="sym-1876597"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::clearAllAccessors

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 692 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::clearAllAccessors()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876689)

Комментарий исходника

```
Clear all registered accessors.
```

<a id="sym-1876598"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::attachAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 697 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::attachAccessor(ValueAccessorBase<Tree,true> &) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876685)

Комментарий исходника

```
@{
@brief Register an accessor for this tree.  Registered accessors are
automatically cleared whenever one of this tree's nodes is deleted.
```

<a id="sym-1876599"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::attachAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 698 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::attachAccessor(ValueAccessorBase<const Tree,true> &) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876686)

<a id="sym-1876600"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::attachAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 703 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::attachAccessor(ValueAccessorBase<Tree,false> &) const
```

AST · строки 703–703

```
703 Пустое тело функции.
```

<a id="sym-1876601"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::attachAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 704 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::attachAccessor(ValueAccessorBase<const Tree,false> &) const
```

AST · строки 704–704

```
704 Пустое тело функции.
```

<a id="sym-1876602"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 709 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAccessor(ValueAccessorBase<Tree,true> &) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876687)

Комментарий исходника

```
@{
Deregister an accessor so that it is no longer automatically cleared.
```

<a id="sym-1876603"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 710 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAccessor(ValueAccessorBase<const Tree,true> &) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876688)

<a id="sym-1876604"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 715 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAccessor(ValueAccessorBase<Tree,false> &) const
```

AST · строки 715–715

```
715 Пустое тело функции.
```

<a id="sym-1876605"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 716 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAccessor(ValueAccessorBase<const Tree,false> &) const
```

AST · строки 716–716

```
716 Пустое тело функции.
```

<a id="sym-1876606"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getBackgroundValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 721 · prototype

```
Metadata::Ptr openvdb::OPENVDB_VERSION_NAME::tree::Tree::getBackgroundValue() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876720)

Комментарий исходника

```
@brief Return this tree's background value wrapped as metadata.
@note Query the metadata object for the value's type.
```

<a id="sym-1876607"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::background

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 728 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::Tree::background() const
```

Возвращает результат mRoot.background без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 728–728

```
728 Возвращает mRoot.background()
```

<a id="sym-1876608"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getIndexRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 731 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::getIndexRange(CoordBBox & bbox) const
```

Передаёт управление mRoot.getIndexRange с аргументами bbox. Сам вызов записан как отдельная инструкция.

AST · строки 731–731

```
731 Вызывает mRoot.getIndexRange(bbox)
```

<a id="sym-1876609"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 740 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::merge(Tree & other,MergePolicy=MERGE_ACTIVE_STATES)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876721)

Комментарий исходника

```
@brief Efficiently merge another tree into this tree using one of several schemes.
@details This operation is primarily intended to combine trees that are mostly
non-overlapping (for example, intermediate trees from computations that are
parallelized across disjoint regions of space).
@note This operation is not guaranteed to produce an optimally sparse tree.
Follow merge() with prune() for optimal sparseness.
@warning This operation always empties the other tree.
```

<a id="sym-1876610"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::topologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 759 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::topologyUnion(const Tree<OtherRootNodeType> & other,const bool preserveTiles=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876722)

Комментарий исходника

```
@brief Union this tree's set of active values with the active values
of the other tree, whose @c ValueType may be different.
@details The resulting state of a value is active if the corresponding value
was already active OR if it is active in the other tree.  Also, a resulting
value maps to a voxel if the corresponding value already mapped to a voxel
OR if it is a voxel in the other tree.  Thus, a resulting value can only
map to a tile if the corresponding value already mapped to a tile
AND if it is a tile value in other tree.

@note This operation modifies only active states, not values.
Specifically, active tiles and voxels in this tree are not changed, and
tiles or voxels that were inactive in this tree but active in the other tree
are marked as active in this tree but left with their original values.

@note If preserveTiles is true, any active tile in this topology
will not be densified by overlapping child topology.
```

<a id="sym-1876611"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::topologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 775 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::topologyIntersection(const Tree<OtherRootNodeType> & other)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876723)

Комментарий исходника

```
@brief Intersects this tree's set of active values with the active values
of the other tree, whose @c ValueType may be different.
@details The resulting state of a value is active only if the corresponding
value was already active AND if it is active in the other tree. Also, a
resulting value maps to a voxel if the corresponding value
already mapped to an active voxel in either of the two grids
and it maps to an active tile or voxel in the other grid.

@note This operation can delete branches in this grid if they
overlap with inactive tiles in the other grid. Likewise active
voxels can be turned into inactive voxels resulting in leaf
nodes with no active values. Thus, it is recommended to
subsequently call tools::pruneInactive.
```

<a id="sym-1876612"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::topologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 788 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::topologyDifference(const Tree<OtherRootNodeType> & other)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876724)

Комментарий исходника

```
@brief Difference this tree's set of active values with the active values
of the other tree, whose @c ValueType may be different. So a
resulting voxel will be active only if the original voxel is
active in this tree and inactive in the other tree.

@note This operation can delete branches in this grid if they
overlap with active tiles in the other grid. Likewise active
voxels can be turned into inactive voxels resulting in leaf
nodes with no active values. Thus, it is recommended to
subsequently call tools::pruneInactive.
```

<a id="sym-1876613"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 835 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine(Tree & other,CombineOp & op,bool prune=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876727)

Комментарий исходника

```
For a given function @c f, use sparse traversal to compute <tt>f(this, other)</tt>
over all corresponding pairs of values (tile or voxel) of this tree and the other tree
and store the result in this tree.
This method is typically more space-efficient than the two-tree combine2(),
since it moves rather than copies nodes from the other tree into this tree.
@note This operation always empties the other tree.
@param other  a tree of the same type as this tree
@param op     a functor of the form <tt>void op(const T& a, const T& b, T& result)</tt>,
where @c T is this tree's @c ValueType, that computes
<tt>result = f(a, b)</tt>
@param prune  if true, prune the resulting tree one branch at a time (this is usually
more space-efficient than pruning the entire tree in one pass)

@par Example:
Compute the per-voxel difference between two floating-point trees,
@c aTree and @c bTree, and store the result in @c aTree (leaving @c bTree empty).
@code
{
struct Local {
static inline void diff(const float& a, const float& b, float& result) {
result = a - b;
}
};
aTree.combine(bTree, Local::diff);
}
@endcode

@par Example:
Compute <tt>f * a + (1 - f) * b</tt> over all voxels of two floating-point trees,
@c aTree and @c bTree, and store the result in @c aTree (leaving @c bTree empty).
@code
namespace {
struct Blend {
Blend(float f): frac(f) {}
inline void operator()(const float& a, const float& b, float& result) const {
result = frac * a + (1.0 - frac) * b;
}
float frac;
};
}
{
aTree.combine(bTree, Blend(0.25)); // 0.25 * a + 0.75 * b
}
@endcode
```

<a id="sym-1876614"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 837 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine(Tree & other,const CombineOp & op,bool prune=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876728)

<a id="sym-1876615"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combineExtended

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 878 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combineExtended(Tree & other,ExtendedCombineOp & op,bool prune=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876729)

Комментарий исходника

```
Like combine(), but with
@param other  a tree of the same type as this tree
@param op     a functor of the form <tt>void op(CombineArgs<ValueType>& args)</tt> that
computes <tt>args.setResult(f(args.a(), args.b()))</tt> and, optionally,
<tt>args.setResultIsActive(g(args.aIsActive(), args.bIsActive()))</tt>
for some functions @c f and @c g
@param prune  if true, prune the resulting tree one branch at a time (this is usually
more space-efficient than pruning the entire tree in one pass)

This variant passes not only the @em a and @em b values but also the active states
of the @em a and @em b values to the functor, which may then return, by calling
@c args.setResultIsActive(), a computed active state for the result value.
By default, the result is active if either the @em a or the @em b value is active.

@see openvdb/Types.h for the definition of the CombineArgs struct.

@par Example:
Replace voxel values in floating-point @c aTree with corresponding values
from floating-point @c bTree (leaving @c bTree empty) wherever the @c bTree
values are larger.  Also, preserve the active states of any transferred values.
@code
{
struct Local {
static inline void max(CombineArgs<float>& args) {
if (args.b() > args.a()) {
// Transfer the B value and its active state.
args.setResult(args.b());
args.setResultIsActive(args.bIsActive());
} else {
// Preserve the A value and its active state.
args.setResult(args.a());
args.setResultIsActive(args.aIsActive());
}
}
};
aTree.combineExtended(bTree, Local::max);
}
@endcode
```

<a id="sym-1876616"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combineExtended

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 880 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combineExtended(Tree & other,const ExtendedCombineOp & op,bool prune=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876730)

<a id="sym-1876617"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 911 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2(const Tree & a,const OtherTreeType & b,CombineOp & op,bool prune=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876731)

Комментарий исходника

```
For a given function @c f, use sparse traversal to compute <tt>f(a, b)</tt> over all
corresponding pairs of values (tile or voxel) of trees A and B and store the result
in this tree.
@param a,b    two trees with the same configuration (levels and node dimensions)
as this tree but with the B tree possibly having a different value type
@param op     a functor of the form <tt>void op(const T1& a, const T2& b, T1& result)</tt>,
where @c T1 is this tree's and the A tree's @c ValueType and @c T2 is the
B tree's @c ValueType, that computes <tt>result = f(a, b)</tt>
@param prune  if true, prune the resulting tree one branch at a time (this is usually
more space-efficient than pruning the entire tree in one pass)

@throw TypeError if the B tree's configuration doesn't match this tree's
or if this tree's ValueType is not constructible from the B tree's ValueType.

@par Example:
Compute the per-voxel difference between two floating-point trees,
@c aTree and @c bTree, and store the result in a third tree.
@code
{
struct Local {
static inline void diff(const float& a, const float& b, float& result) {
result = a - b;
}
};
FloatTree resultTree;
resultTree.combine2(aTree, bTree, Local::diff);
}
@endcode
```

<a id="sym-1876618"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 913 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2(const Tree & a,const OtherTreeType & b,const CombineOp & op,bool prune=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876732)

<a id="sym-1876619"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2Extended

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 989 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2Extended(const Tree & a,const OtherTreeType & b,ExtendedCombineOp & op,bool prune=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876733)

Комментарий исходника

```
Like combine2(), but with
@param a,b    two trees with the same configuration (levels and node dimensions)
as this tree but with the B tree possibly having a different value type
@param op     a functor of the form <tt>void op(CombineArgs<T1, T2>& args)</tt>, where
@c T1 is this tree's and the A tree's @c ValueType and @c T2 is the B tree's
@c ValueType, that computes <tt>args.setResult(f(args.a(), args.b()))</tt>
and, optionally,
<tt>args.setResultIsActive(g(args.aIsActive(), args.bIsActive()))</tt>
for some functions @c f and @c g
@param prune  if true, prune the resulting tree one branch at a time (this is usually
more space-efficient than pruning the entire tree in one pass)
This variant passes not only the @em a and @em b values but also the active states
of the @em a and @em b values to the functor, which may then return, by calling
<tt>args.setResultIsActive()</tt>, a computed active state for the result value.
By default, the result is active if either the @em a or the @em b value is active.

@throw TypeError if the B tree's configuration doesn't match this tree's
or if this tree's ValueType is not constructible from the B tree's ValueType.

@see openvdb/Types.h for the definition of the CombineArgs struct.

@par Example:
Compute the per-voxel maximum values of two single-precision floating-point trees,
@c aTree and @c bTree, and store the result in a third tree.  Set the active state
of each output value to that of the larger of the two input values.
@code
{
struct Local {
static inline void max(CombineArgs<float>& args) {
if (args.b() > args.a()) {
// Transfer the B value and its active state.
args.setResult(args.b());
args.setResultIsActive(args.bIsActive());
} else {
// Preserve the A value and its active state.
args.setResult(args.a());
args.setResultIsActive(args.aIsActive());
}
}
};
FloatTree aTree = ...;
FloatTree bTree = ...;
FloatTree resultTree;
resultTree.combine2Extended(aTree, bTree, Local::max);
}
@endcode

@par Example:
Compute the per-voxel maximum values of a double-precision and a single-precision
floating-point tree, @c aTree and @c bTree, and store the result in a third,
double-precision tree.  Set the active state of each output value to that of
the larger of the two input values.
@code
{
struct Local {
static inline void max(CombineArgs<double, float>& args) {
if (args.b() > args.a()) {
// Transfer the B value and its active state.
args.setResult(args.b());
args.setResultIsActive(args.bIsActive());
} else {
// Preserve the A value and its active state.
args.setResult(args.a());
args.setResultIsActive(args.aIsActive());
}
}
};
DoubleTree aTree = ...;
FloatTree bTree = ...;
DoubleTree resultTree;
resultTree.combine2Extended(aTree, bTree, Local::max);
}
@endcode
```

<a id="sym-1876620"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2Extended

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 992 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2Extended(const Tree & a,const OtherTreeType & b,const ExtendedCombineOp &,bool prune=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876734)

<a id="sym-1876621"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginRootChildren

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1000 · function

```
RootNodeType::ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginRootChildren() const
```

Возвращает результат mRoot.cbeginChildOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1000–1000

```
1000 Возвращает mRoot.cbeginChildOn()
```

<a id="sym-1876622"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginRootChildren

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1001 · function

```
RootNodeType::ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginRootChildren() const
```

Возвращает результат mRoot.cbeginChildOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1001–1001

```
1001 Возвращает mRoot.cbeginChildOn()
```

<a id="sym-1876623"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginRootChildren

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1002 · function

```
RootNodeType::ChildOnIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginRootChildren()
```

Возвращает результат mRoot.beginChildOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1002–1002

```
1002 Возвращает mRoot.beginChildOn()
```

<a id="sym-1876624"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginRootTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1007 · function

```
RootNodeType::ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginRootTiles() const
```

Возвращает результат mRoot.cbeginChildOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1007–1007

```
1007 Возвращает mRoot.cbeginChildOff()
```

<a id="sym-1876625"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginRootTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1008 · function

```
RootNodeType::ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginRootTiles() const
```

Возвращает результат mRoot.cbeginChildOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1008–1008

```
1008 Возвращает mRoot.cbeginChildOff()
```

<a id="sym-1876626"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginRootTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1009 · function

```
RootNodeType::ChildOffIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginRootTiles()
```

Возвращает результат mRoot.beginChildOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1009–1009

```
1009 Возвращает mRoot.beginChildOff()
```

<a id="sym-1876627"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginRootDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1014 · function

```
RootNodeType::ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginRootDense() const
```

Возвращает результат mRoot.cbeginChildAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1014–1014

```
1014 Возвращает mRoot.cbeginChildAll()
```

<a id="sym-1876628"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginRootDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1015 · function

```
RootNodeType::ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginRootDense() const
```

Возвращает результат mRoot.cbeginChildAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1015–1015

```
1015 Возвращает mRoot.cbeginChildAll()
```

<a id="sym-1876629"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginRootDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1016 · function

```
RootNodeType::ChildAllIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginRootDense()
```

Возвращает результат mRoot.beginChildAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1016–1016

```
1016 Возвращает mRoot.beginChildAll()
```

<a id="sym-1876630"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1034 · function

```
NodeIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginNode()
```

Возвращает результат NodeIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1034–1034

```
1034 Возвращает NodeIter(*this)
```

<a id="sym-1876631"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1035 · function

```
NodeCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginNode() const
```

Возвращает результат NodeCIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1035–1035

```
1035 Возвращает NodeCIter(*this)
```

<a id="sym-1876632"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1036 · function

```
NodeCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginNode() const
```

Возвращает результат NodeCIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1036–1036

```
1036 Возвращает NodeCIter(*this)
```

<a id="sym-1876633"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1041 · function

```
LeafIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginLeaf()
```

Возвращает результат LeafIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1041–1041

```
1041 Возвращает LeafIter(*this)
```

<a id="sym-1876634"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1042 · function

```
LeafCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginLeaf() const
```

Возвращает результат LeafCIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1042–1042

```
1042 Возвращает LeafCIter(*this)
```

<a id="sym-1876635"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1043 · function

```
LeafCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginLeaf() const
```

Возвращает результат LeafCIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1043–1043

```
1043 Возвращает LeafCIter(*this)
```

<a id="sym-1876636"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1055 · function

```
ValueAllIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginValueAll()
```

Возвращает результат ValueAllIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1055–1055

```
1055 Возвращает ValueAllIter(*this)
```

<a id="sym-1876637"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1056 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginValueAll() const
```

Возвращает результат ValueAllCIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1056–1056

```
1056 Возвращает ValueAllCIter(*this)
```

<a id="sym-1876638"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1057 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginValueAll() const
```

Возвращает результат ValueAllCIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1057–1057

```
1057 Возвращает ValueAllCIter(*this)
```

<a id="sym-1876639"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1061 · function

```
ValueOnIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginValueOn()
```

Возвращает результат ValueOnIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1061–1061

```
1061 Возвращает ValueOnIter(*this)
```

<a id="sym-1876640"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1062 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginValueOn() const
```

Возвращает результат ValueOnCIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1062–1062

```
1062 Возвращает ValueOnCIter(*this)
```

<a id="sym-1876641"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1063 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginValueOn() const
```

Возвращает результат ValueOnCIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1063–1063

```
1063 Возвращает ValueOnCIter(*this)
```

<a id="sym-1876642"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1067 · function

```
ValueOffIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginValueOff()
```

Возвращает результат ValueOffIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1067–1067

```
1067 Возвращает ValueOffIter(*this)
```

<a id="sym-1876643"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1068 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::beginValueOff() const
```

Возвращает результат ValueOffCIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1068–1068

```
1068 Возвращает ValueOffCIter(*this)
```

<a id="sym-1876644"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1069 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbeginValueOff() const
```

Возвращает результат ValueOffCIter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1069–1069

```
1069 Возвращает ValueOffCIter(*this)
```

<a id="sym-1876645"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1074 · prototype

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::Tree::begin()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876669)

Комментарий исходника

```
@brief Return an iterator of type @c IterT (for example, begin<ValueOnIter>() is
equivalent to beginValueOn()).
```

<a id="sym-1876646"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbegin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1077 · prototype

```
CIterT openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbegin() const
```

Комментарий исходника

```
@brief Return a const iterator of type CIterT (for example, cbegin<ValueOnCIter>()
is equivalent to cbeginValueOn()).
```

<a id="sym-1876647"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAllAccessors

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1086 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAllAccessors()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876690)

Комментарий исходника

```
@brief Notify all registered accessors, by calling ValueAccessor::release(),
that this tree is about to be deleted.
```

<a id="sym-1876648"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::DeallocateNodes::DeallocateNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1091 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::Tree::DeallocateNodes::DeallocateNodes(std::vector<NodeType * > & nodes)
```

AST · строки 1091–1092

```
1092 Инициализирует — : mNodes(nodes.empty() ? nullptr : &nodes.front())
1092 Пустое тело функции.
```

<a id="sym-1876649"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::DeallocateNodes::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1093 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::DeallocateNodes::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1093–1097

```
1094 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1095   Операция — delete mNodes[n]
1095   Записывает в mNodes[n] значение nullptr
```

<a id="sym-1876650"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1144 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::readTopology(std::istream & is,bool)
```

AST · строки 1144–1149

```
1146 Объявляет — int32_t bufferCount;
1147 Вызывает is.read(reinterpret_cast<char*>(&bufferCount), sizeof(int32_t))
1148 Если (bufferCount != 1)
1148   Вызывает OPENVDB_LOG_WARN("multi-buffer trees are no longer supported")
```

<a id="sym-1876651"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1153 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::writeTopology(std::ostream & os,bool) const
```

AST · строки 1153–1157

```
1155 Объявляет — int32_t bufferCount = 1;
1156 Вызывает os.write(reinterpret_cast<char*>(&bufferCount), sizeof(int32_t))
```

<a id="sym-1876652"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1161 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeBase::print(std::ostream & os,int) const
```

AST · строки 1161–1169

```
1163 Операция — os << "    Tree Type: " << type() << "    Active Voxel Count: " << activeVoxelCount() << std::endl << "    Active tile Count: " << activeTileCount() << std::endl << "    Inactive Voxel Count: " << inactiveVoxelCount() << std::endl << "    Leaf Node Count: " << leafCount() << std::endl << "    Non-leaf Node Count: " << nonLeafCount() << std::endl
```

<a id="sym-1876653"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1184 · function

```
TreeT::RootNodeType::ChildOnIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(TreeT & tree)
```

Возвращает результат tree.beginRootChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1184–1186

```
1185 Возвращает tree.beginRootChildren()
```

<a id="sym-1876654"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1190 · function

```
TreeT::RootNodeType::ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(const TreeT & tree)
```

Возвращает результат tree.cbeginRootChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1190–1192

```
1191 Возвращает tree.cbeginRootChildren()
```

<a id="sym-1876655"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1196 · function

```
TreeT::RootNodeType::ChildOffIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(TreeT & tree)
```

Возвращает результат tree.beginRootTiles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1196–1198

```
1197 Возвращает tree.beginRootTiles()
```

<a id="sym-1876656"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1202 · function

```
TreeT::RootNodeType::ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(const TreeT & tree)
```

Возвращает результат tree.cbeginRootTiles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1202–1204

```
1203 Возвращает tree.cbeginRootTiles()
```

<a id="sym-1876657"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1208 · function

```
TreeT::RootNodeType::ChildAllIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(TreeT & tree)
```

Возвращает результат tree.beginRootDense без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1210

```
1209 Возвращает tree.beginRootDense()
```

<a id="sym-1876658"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1214 · function

```
TreeT::RootNodeType::ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(const TreeT & tree)
```

Возвращает результат tree.cbeginRootDense без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1214–1216

```
1215 Возвращает tree.cbeginRootDense()
```

<a id="sym-1876659"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1220 · function

```
TreeT::NodeIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(TreeT & tree)
```

Возвращает результат tree.beginNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1220–1220

```
1220 Возвращает tree.beginNode()
```

<a id="sym-1876660"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1224 · function

```
TreeT::NodeCIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(const TreeT & tree)
```

Возвращает результат tree.cbeginNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1224–1224

```
1224 Возвращает tree.cbeginNode()
```

<a id="sym-1876661"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1228 · function

```
TreeT::LeafIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(TreeT & tree)
```

Возвращает результат tree.beginLeaf без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1228–1228

```
1228 Возвращает tree.beginLeaf()
```

<a id="sym-1876662"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1232 · function

```
TreeT::LeafCIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(const TreeT & tree)
```

Возвращает результат tree.cbeginLeaf без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1232–1232

```
1232 Возвращает tree.cbeginLeaf()
```

<a id="sym-1876663"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1236 · function

```
TreeT::ValueOnIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(TreeT & tree)
```

Возвращает результат tree.beginValueOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1236–1236

```
1236 Возвращает tree.beginValueOn()
```

<a id="sym-1876664"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1240 · function

```
TreeT::ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(const TreeT & tree)
```

Возвращает результат tree.cbeginValueOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1240–1240

```
1240 Возвращает tree.cbeginValueOn()
```

<a id="sym-1876665"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1244 · function

```
TreeT::ValueOffIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(TreeT & tree)
```

Возвращает результат tree.beginValueOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1244–1244

```
1244 Возвращает tree.beginValueOff()
```

<a id="sym-1876666"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1248 · function

```
TreeT::ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(const TreeT & tree)
```

Возвращает результат tree.cbeginValueOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1248–1248

```
1248 Возвращает tree.cbeginValueOff()
```

<a id="sym-1876667"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1252 · function

```
TreeT::ValueAllIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(TreeT & tree)
```

Возвращает результат tree.beginValueAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1252–1252

```
1252 Возвращает tree.beginValueAll()
```

<a id="sym-1876668"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1256 · function

```
TreeT::ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tree::TreeIterTraits::begin(const TreeT & tree)
```

Возвращает результат tree.cbeginValueAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1256–1256

```
1256 Возвращает tree.cbeginValueAll()
```

<a id="sym-1876669"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1263 · function

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::Tree::begin()
```

AST · строки 1263–1266

```
1265 Возвращает TreeIterTraits<Tree, IterT>::begin(*this)
```

<a id="sym-1876670"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbegin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1272 · function

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::Tree::cbegin() const
```

AST · строки 1272–1275

```
1274 Возвращает TreeIterTraits<Tree, IterT>::begin(*this)
```

<a id="sym-1876671"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1283 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::readTopology(std::istream & is,bool saveFloatAsHalf)
```

AST · строки 1283–1288

```
1285 Вызывает this->clearAllAccessors()
1286 Вызывает TreeBase::readTopology(is, saveFloatAsHalf)
1287 Вызывает mRoot.readTopology(is, saveFloatAsHalf)
```

<a id="sym-1876672"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1293 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::writeTopology(std::ostream & os,bool saveFloatAsHalf) const
```

AST · строки 1293–1297

```
1295 Вызывает TreeBase::writeTopology(os, saveFloatAsHalf)
1296 Вызывает mRoot.writeTopology(os, saveFloatAsHalf)
```

<a id="sym-1876673"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1302 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::readBuffers(std::istream & is,bool saveFloatAsHalf)
```

AST · строки 1302–1306

```
1304 Вызывает this->clearAllAccessors()
1305 Вызывает mRoot.readBuffers(is, saveFloatAsHalf)
```

<a id="sym-1876674"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1311 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::readBuffers(std::istream & is,const CoordBBox & bbox,bool saveFloatAsHalf)
```

AST · строки 1311–1315

```
1313 Вызывает this->clearAllAccessors()
1314 Вызывает mRoot.readBuffers(is, bbox, saveFloatAsHalf)
```

<a id="sym-1876675"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::readNonresidentBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1320 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::readNonresidentBuffers() const
```

AST · строки 1320–1326

```
1322 Цикл — for (LeafCIter it = this->cbeginLeaf(); it; ++it)
1324   Вызывает it->getValue(Index(0))
```

<a id="sym-1876676"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1331 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::writeBuffers(std::ostream & os,bool saveFloatAsHalf) const
```

Передаёт управление mRoot.writeBuffers с аргументами os, saveFloatAsHalf. Сам вызов записан как отдельная инструкция.

AST · строки 1331–1334

```
1333 Вызывает mRoot.writeBuffers(os, saveFloatAsHalf)
```

<a id="sym-1876677"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1340 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::getNodes(ArrayT & array)
```

AST · строки 1340–1346

```
1342 Операция — using NodeT = typename std::remove_pointer<typename ArrayT::value_type>::type;
1343 Операция — static_assert(!std::is_same<NodeT, RootNodeType>::value, "getNodes() does not work for the RootNode. Use Tree::root()");
1345 Вызывает mRoot.getNodes(array)
```

<a id="sym-1876678"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1352 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::getNodes(ArrayT & array) const
```

AST · строки 1352–1358

```
1354 Операция — using NodeT = typename std::remove_pointer<typename ArrayT::value_type>::type;
1355 Операция — static_assert(!std::is_same<NodeT, const RootNodeType>::value, "getNodes() does not work for the RootNode. Use Tree::root()");
1357 Вызывает mRoot.getNodes(array)
```

<a id="sym-1876679"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1363 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::clear()
```

AST · строки 1363–1380

```
1365 Объявляет — std::vector<LeafNodeType*> leafnodes;
1366 Вызывает this->stealNodes(leafnodes)
1368 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, leafnodes.size()), DeallocateNodes<LeafNodeType>(leafnodes))
1371 Объявляет — std::vector<typename RootNodeType::ChildNodeType*> internalNodes;
1372 Вызывает this->stealNodes(internalNodes)
1374 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, internalNodes.size()), DeallocateNodes<typename RootNodeType::ChildNodeType>(internalNodes))
1377 Вызывает mRoot.clear()
1379 Вызывает this->clearAllAccessors()
```

<a id="sym-1876680"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1388 · function

```
Tree<RootNodeType>::Accessor openvdb::OPENVDB_VERSION_NAME::tree::Tree::getAccessor()
```

Возвращает результат Accessor с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1388–1391

```
1390 Возвращает Accessor(*this)
```

<a id="sym-1876681"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getUnsafeAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1395 · function

```
Tree<RootNodeType>::UnsafeAccessor openvdb::OPENVDB_VERSION_NAME::tree::Tree::getUnsafeAccessor()
```

Возвращает результат UnsafeAccessor с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1395–1398

```
1397 Возвращает UnsafeAccessor(*this)
```

<a id="sym-1876682"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1402 · function

```
Tree<RootNodeType>::ConstAccessor openvdb::OPENVDB_VERSION_NAME::tree::Tree::getAccessor() const
```

Возвращает результат ConstAccessor с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1402–1405

```
1404 Возвращает ConstAccessor(*this)
```

<a id="sym-1876683"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getConstAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1409 · function

```
Tree<RootNodeType>::ConstAccessor openvdb::OPENVDB_VERSION_NAME::tree::Tree::getConstAccessor() const
```

Возвращает результат ConstAccessor с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1409–1412

```
1411 Возвращает ConstAccessor(*this)
```

<a id="sym-1876684"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getConstUnsafeAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1416 · function

```
Tree<RootNodeType>::ConstUnsafeAccessor openvdb::OPENVDB_VERSION_NAME::tree::Tree::getConstUnsafeAccessor()
```

Возвращает результат ConstUnsafeAccessor с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1416–1419

```
1418 Возвращает ConstUnsafeAccessor(*this)
```

<a id="sym-1876685"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::attachAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1423 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::attachAccessor(ValueAccessorBase<Tree,true> & accessor) const
```

AST · строки 1423–1427

```
1425 Объявляет — typename AccessorRegistry::accessor a;
1426 Вызывает mAccessorRegistry.insert(a, &accessor)
```

<a id="sym-1876686"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::attachAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1432 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::attachAccessor(ValueAccessorBase<const Tree,true> & accessor) const
```

AST · строки 1432–1436

```
1434 Объявляет — typename ConstAccessorRegistry::accessor a;
1435 Вызывает mConstAccessorRegistry.insert(a, &accessor)
```

<a id="sym-1876687"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1441 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAccessor(ValueAccessorBase<Tree,true> & accessor) const
```

Передаёт управление mAccessorRegistry.erase с аргументами &accessor. Сам вызов записан как отдельная инструкция.

AST · строки 1441–1444

```
1443 Вызывает mAccessorRegistry.erase(&accessor)
```

<a id="sym-1876688"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1449 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAccessor(ValueAccessorBase<const Tree,true> & accessor) const
```

Передаёт управление mConstAccessorRegistry.erase с аргументами &accessor. Сам вызов записан как отдельная инструкция.

AST · строки 1449–1452

```
1451 Вызывает mConstAccessorRegistry.erase(&accessor)
```

<a id="sym-1876689"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::clearAllAccessors

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1457 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::clearAllAccessors()
```

AST · строки 1457–1470

```
1459 Цикл — for (typename AccessorRegistry::iterator it = mAccessorRegistry.begin(); it != mAccessorRegistry.end(); ++it)
1462   Если (it->first)
1462     Вызывает it->first->clear()
1465 Цикл — for (typename ConstAccessorRegistry::iterator it = mConstAccessorRegistry.begin(); it != mConstAccessorRegistry.end(); ++it)
1468   Если (it->first)
1468     Вызывает it->first->clear()
```

<a id="sym-1876690"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAllAccessors

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1475 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::releaseAllAccessors()
```

AST · строки 1475–1492

```
1477 Вызывает mAccessorRegistry.erase(nullptr)
1478 Цикл — for (typename AccessorRegistry::iterator it = mAccessorRegistry.begin(); it != mAccessorRegistry.end(); ++it)
1481   Вызывает it->first->release()
1483 Вызывает mAccessorRegistry.clear()
1485 Вызывает mAccessorRegistry.erase(nullptr)
1486 Цикл — for (typename ConstAccessorRegistry::iterator it = mConstAccessorRegistry.begin(); it != mConstAccessorRegistry.end(); ++it)
1489   Вызывает it->first->release()
1491 Вызывает mConstAccessorRegistry.clear()
```

<a id="sym-1876691"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1500 · function

```
const typename RootNodeType::ValueType & openvdb::OPENVDB_VERSION_NAME::tree::Tree::getValue(const Coord & xyz) const
```

Возвращает результат mRoot.getValue с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1500–1503

```
1502 Возвращает mRoot.getValue(xyz)
```

<a id="sym-1876692"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1509 · function

```
const typename RootNodeType::ValueType & openvdb::OPENVDB_VERSION_NAME::tree::Tree::getValue(const Coord & xyz,AccessT & accessor) const
```

Возвращает результат accessor.getValue с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1509–1512

```
1511 Возвращает accessor.getValue(xyz)
```

<a id="sym-1876693"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getValueDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1517 · function

```
int openvdb::OPENVDB_VERSION_NAME::tree::Tree::getValueDepth(const Coord & xyz) const
```

Возвращает результат mRoot.getValueDepth с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1517–1520

```
1519 Возвращает mRoot.getValueDepth(xyz)
```

<a id="sym-1876694"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1525 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOff(const Coord & xyz)
```

Передаёт управление mRoot.setValueOff с аргументами xyz. Сам вызов записан как отдельная инструкция.

AST · строки 1525–1528

```
1527 Вызывает mRoot.setValueOff(xyz)
```

<a id="sym-1876695"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1533 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOff(const Coord & xyz,const ValueType & value)
```

Передаёт управление mRoot.setValueOff с аргументами xyz, value. Сам вызов записан как отдельная инструкция.

AST · строки 1533–1536

```
1535 Вызывает mRoot.setValueOff(xyz, value)
```

<a id="sym-1876696"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1541 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setActiveState(const Coord & xyz,bool on)
```

Передаёт управление mRoot.setActiveState с аргументами xyz, on. Сам вызов записан как отдельная инструкция.

AST · строки 1541–1544

```
1543 Вызывает mRoot.setActiveState(xyz, on)
```

<a id="sym-1876697"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1549 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValue(const Coord & xyz,const ValueType & value)
```

Передаёт управление mRoot.setValueOn с аргументами xyz, value. Сам вызов записан как отдельная инструкция.

AST · строки 1549–1552

```
1551 Вызывает mRoot.setValueOn(xyz, value)
```

<a id="sym-1876698"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1556 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOnly(const Coord & xyz,const ValueType & value)
```

Передаёт управление mRoot.setValueOnly с аргументами xyz, value. Сам вызов записан как отдельная инструкция.

AST · строки 1556–1559

```
1558 Вызывает mRoot.setValueOnly(xyz, value)
```

<a id="sym-1876699"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1564 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValue(const Coord & xyz,const ValueType & value,AccessT & accessor)
```

Передаёт управление accessor.setValue с аргументами xyz, value. Сам вызов записан как отдельная инструкция.

AST · строки 1564–1567

```
1566 Вызывает accessor.setValue(xyz, value)
```

<a id="sym-1876700"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1572 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOn(const Coord & xyz)
```

Передаёт управление mRoot.setActiveState с аргументами xyz, true. Сам вызов записан как отдельная инструкция.

AST · строки 1572–1575

```
1574 Вызывает mRoot.setActiveState(xyz, true)
```

<a id="sym-1876701"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1580 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::setValueOn(const Coord & xyz,const ValueType & value)
```

Передаёт управление mRoot.setValueOn с аргументами xyz, value. Сам вызов записан как отдельная инструкция.

AST · строки 1580–1583

```
1582 Вызывает mRoot.setValueOn(xyz, value)
```

<a id="sym-1876702"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1589 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::modifyValue(const Coord & xyz,const ModifyOp & op)
```

Передаёт управление mRoot.modifyValue с аргументами xyz, op. Сам вызов записан как отдельная инструкция.

AST · строки 1589–1592

```
1591 Вызывает mRoot.modifyValue(xyz, op)
```

<a id="sym-1876703"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::modifyValueAndActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1598 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::modifyValueAndActiveState(const Coord & xyz,const ModifyOp & op)
```

Передаёт управление mRoot.modifyValueAndActiveState с аргументами xyz, op. Сам вызов записан как отдельная инструкция.

AST · строки 1598–1601

```
1600 Вызывает mRoot.modifyValueAndActiveState(xyz, op)
```

<a id="sym-1876704"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1606 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeValue(const Coord & xyz,ValueType & value) const
```

Возвращает результат mRoot.probeValue с аргументами xyz, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1606–1609

```
1608 Возвращает mRoot.probeValue(xyz, value)
```

<a id="sym-1876705"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1617 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::addTile(Index level,const Coord & xyz,const ValueType & value,bool active)
```

Передаёт управление mRoot.addTile с аргументами level, xyz, value, active. Сам вызов записан как отдельная инструкция.

AST · строки 1617–1621

```
1620 Вызывает mRoot.addTile(level, xyz, value, active)
```

<a id="sym-1876706"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::stealNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1627 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::Tree::stealNode(const Coord & xyz,const ValueType & value,bool active)
```

AST · строки 1627–1631

```
1629 Вызывает this->clearAllAccessors()
1630 Возвращает mRoot.template stealNode<NodeT>(xyz, value, active)
```

<a id="sym-1876707"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::touchLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1636 · function

```
RootNodeType::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::Tree::touchLeaf(const Coord & xyz)
```

Возвращает результат mRoot.touchLeaf с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1636–1639

```
1638 Возвращает mRoot.touchLeaf(xyz)
```

<a id="sym-1876708"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1644 · function

```
RootNodeType::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeLeaf(const Coord & xyz)
```

Возвращает результат mRoot.probeLeaf с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1644–1647

```
1646 Возвращает mRoot.probeLeaf(xyz)
```

<a id="sym-1876709"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeConstLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1652 · function

```
const typename RootNodeType::LeafNodeType * openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeConstLeaf(const Coord & xyz) const
```

Возвращает результат mRoot.probeConstLeaf с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1652–1655

```
1654 Возвращает mRoot.probeConstLeaf(xyz)
```

<a id="sym-1876710"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1661 · function

```
NodeType * openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeNode(const Coord & xyz)
```

AST · строки 1661–1664

```
1663 Возвращает mRoot.template probeNode<NodeType>(xyz)
```

<a id="sym-1876711"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1670 · function

```
const NodeType * openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeNode(const Coord & xyz) const
```

AST · строки 1670–1673

```
1672 Возвращает this->template probeConstNode<NodeType>(xyz)
```

<a id="sym-1876712"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeConstNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1679 · function

```
const NodeType * openvdb::OPENVDB_VERSION_NAME::tree::Tree::probeConstNode(const Coord & xyz) const
```

AST · строки 1679–1682

```
1681 Возвращает mRoot.template probeConstNode<NodeType>(xyz)
```

<a id="sym-1876713"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1690 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::clip(const CoordBBox & bbox)
```

AST · строки 1690–1694

```
1692 Вызывает this->clearAllAccessors()
1693 Возвращает mRoot.clip(bbox)
```

<a id="sym-1876714"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::clipUnallocatedNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1699 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::clipUnallocatedNodes()
```

AST · строки 1699–1709

```
1701 Вызывает this->clearAllAccessors()
1702 Цикл — for (LeafIter it = this->beginLeaf(); it; )
1703   Объявляет — const LeafNodeType* leaf = it.getLeaf();
1704   Операция — ++it
1705   Если (!leaf->isAllocated())
1706     Вызывает this->addTile(/*level=*/0, leaf->origin(), this->background(), /*active=*/false)
```

<a id="sym-1876715"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::unallocatedLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1714 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::Tree::unallocatedLeafCount() const
```

AST · строки 1714–1719

```
1716 Объявляет — Index64 sum = 0;
1717 Цикл — for (auto it = this->cbeginLeaf(); it; ++it)
1717   Если (!it->isAllocated())
1717     Операция — ++sum
1718 Возвращает sum
```

<a id="sym-1876716"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::unallocatedLeafCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1723 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::tree::Tree::unallocatedLeafCount() const
```

AST · строки 1723–1728

```
1725 Объявляет — Index32 sum = 0;
1726 Цикл — for (auto it = this->cbeginLeaf(); it; ++it)
1726   Если (!it->isAllocated())
1726     Операция — ++sum
1727 Возвращает sum
```

<a id="sym-1876717"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::sparseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1734 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::sparseFill(const CoordBBox & bbox,const ValueType & value,bool active)
```

AST · строки 1734–1738

```
1736 Вызывает this->clearAllAccessors()
1737 Возвращает mRoot.sparseFill(bbox, value, active)
```

<a id="sym-1876718"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::denseFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1743 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::denseFill(const CoordBBox & bbox,const ValueType & value,bool active)
```

AST · строки 1743–1747

```
1745 Вызывает this->clearAllAccessors()
1746 Возвращает mRoot.denseFill(bbox, value, active)
```

<a id="sym-1876719"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::voxelizeActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1752 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::voxelizeActiveTiles(bool threaded)
```

AST · строки 1752–1756

```
1754 Вызывает this->clearAllAccessors()
1755 Вызывает mRoot.voxelizeActiveTiles(threaded)
```

<a id="sym-1876720"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getBackgroundValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1761 · function

```
Metadata::Ptr openvdb::OPENVDB_VERSION_NAME::tree::Tree::getBackgroundValue() const
```

AST · строки 1761–1773

```
1763 Объявляет — Metadata::Ptr result;
1764 Если (Metadata::isRegisteredType(valueType()))
1765   Операция — using MetadataT = TypedMetadata<ValueType>;
1766   Записывает в result значение Metadata::createMetadata(valueType())
1767   Если (result->typeName() == MetadataT::staticTypeName())
1768     Объявляет — MetadataT* m = static_cast<MetadataT*>(result.get());
1769     Записывает в m->value() значение mRoot.background()
1772 Возвращает result
```

<a id="sym-1876721"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1781 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::merge(Tree & other,MergePolicy policy)
```

AST · строки 1781–1793

```
1783 Вызывает this->clearAllAccessors()
1784 Вызывает other.clearAllAccessors()
1785 Выбор ветви — switch (policy)
1786   Ветка MERGE_ACTIVE_STATES
1787     Вызывает mRoot.template merge<MERGE_ACTIVE_STATES>(other.mRoot)
1787     Выходит из ближайшего цикла или switch — break;
1788   Ветка MERGE_NODES
1789     Вызывает mRoot.template merge<MERGE_NODES>(other.mRoot)
1789     Выходит из ближайшего цикла или switch — break;
1790   Ветка MERGE_ACTIVE_STATES_AND_NODES
1791     Вызывает mRoot.template merge<MERGE_ACTIVE_STATES_AND_NODES>(other.mRoot)
1791     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1876722"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::topologyUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1799 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::topologyUnion(const Tree<OtherRootNodeType> & other,const bool preserveTiles)
```

AST · строки 1799–1803

```
1801 Вызывает this->clearAllAccessors()
1802 Вызывает mRoot.topologyUnion(other.root(), preserveTiles)
```

<a id="sym-1876723"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::topologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1808 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::topologyIntersection(const Tree<OtherRootNodeType> & other)
```

AST · строки 1808–1812

```
1810 Вызывает this->clearAllAccessors()
1811 Вызывает mRoot.topologyIntersection(other.root())
```

<a id="sym-1876724"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::topologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1817 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::topologyDifference(const Tree<OtherRootNodeType> & other)
```

AST · строки 1817–1821

```
1819 Вызывает this->clearAllAccessors()
1820 Вызывает mRoot.topologyDifference(other.root())
```

<a id="sym-1876725"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::CombineOpAdapter::CombineOpAdapter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1831 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::CombineOpAdapter::CombineOpAdapter(CombineOp & _op)
```

AST · строки 1831–1831

```
1831 Инициализирует — : op(_op)
1831 Пустое тело функции.
```

<a id="sym-1876726"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::CombineOpAdapter::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1833 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::CombineOpAdapter::operator ()(CombineArgs<AValueT,BValueT> & args) const
```

AST · строки 1833–1835

```
1834 Вызывает op(args.a(), args.b(), args.result())
```

<a id="sym-1876727"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1844 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine(Tree & other,CombineOp & op,bool prune)
```

AST · строки 1844–1848

```
1846 Объявляет — CombineOpAdapter<ValueType, CombineOp> extendedOp(op);
1847 Вызывает this->combineExtended(other, extendedOp, prune)
```

<a id="sym-1876728"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1856 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine(Tree & other,const CombineOp & op,bool prune)
```

AST · строки 1856–1860

```
1858 Объявляет — CombineOpAdapter<ValueType, const CombineOp> extendedOp(op);
1859 Вызывает this->combineExtended(other, extendedOp, prune)
```

<a id="sym-1876729"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combineExtended

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1866 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combineExtended(Tree & other,ExtendedCombineOp & op,bool prune)
```

AST · строки 1866–1870

```
1868 Вызывает this->clearAllAccessors()
1869 Вызывает mRoot.combine(other.root(), op, prune)
```

<a id="sym-1876730"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combineExtended

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1878 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combineExtended(Tree & other,const ExtendedCombineOp & op,bool prune)
```

AST · строки 1878–1882

```
1880 Вызывает this->clearAllAccessors()
1881 Вызывает mRoot.template combine<const ExtendedCombineOp>(other.mRoot, op, prune)
```

<a id="sym-1876731"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1888 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2(const Tree & a,const OtherTreeType & b,CombineOp & op,bool prune)
```

AST · строки 1888–1892

```
1890 Объявляет — CombineOpAdapter<ValueType, CombineOp, typename OtherTreeType::ValueType> extendedOp(op);
1891 Вызывает this->combine2Extended(a, b, extendedOp, prune)
```

<a id="sym-1876732"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1900 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2(const Tree & a,const OtherTreeType & b,const CombineOp & op,bool prune)
```

AST · строки 1900–1904

```
1902 Объявляет — CombineOpAdapter<ValueType, const CombineOp, typename OtherTreeType::ValueType> extendedOp(op);
1903 Вызывает this->combine2Extended(a, b, extendedOp, prune)
```

<a id="sym-1876733"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2Extended

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1910 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2Extended(const Tree & a,const OtherTreeType & b,ExtendedCombineOp & op,bool prune)
```

AST · строки 1910–1915

```
1913 Вызывает this->clearAllAccessors()
1914 Вызывает mRoot.combine2(a.root(), b.root(), op, prune)
```

<a id="sym-1876734"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2Extended

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1924 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::combine2Extended(const Tree & a,const OtherTreeType & b,const ExtendedCombineOp & op,bool prune)
```

AST · строки 1924–1929

```
1927 Вызывает this->clearAllAccessors()
1928 Вызывает mRoot.template combine2<const ExtendedCombineOp>(a.root(), b.root(), op, prune)
```

<a id="sym-1876735"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::treeType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1937 · function

```
const Name & openvdb::OPENVDB_VERSION_NAME::tree::Tree::treeType()
```

AST · строки 1937–1952

```
1939 Объявляет — static std::string sTreeTypeName = []() { // @todo use RootNode::NodeChain::foreach() instead std::vector<Index> dims; Tree::getNodeLog2Dims(dims); std::ostringstream ostr; ostr << "Tree_" << typeNameAsString<BuildType>(); for (size_t i = 1, N = dims.size(); i < N; ++i) { // start from 1 to skip the RootNode ostr << "_" << dims[i]; } return ostr.str(); }();
1951 Возвращает sTreeTypeName
```

<a id="sym-1876736"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::treeType::__anonf04ea7170102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1940 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::Tree::treeType::__anonf04ea7170102()
```

Лямбда AST · строки 1940–1950

```
1939 Захват лямбды — []
1942 Объявляет — std::vector<Index> dims;
1943 Вызывает Tree::getNodeLog2Dims(dims)
1944 Объявляет — std::ostringstream ostr;
1945 Операция — ostr << "Tree_" << typeNameAsString<BuildType>()
1946 Цикл — for (size_t i = 1, N = dims.size(); i < N; ++i)
1947   Операция — ostr << "_" << dims[i]
1949 Возвращает ostr.str()
```

<a id="sym-1876737"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::hasSameTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1958 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::hasSameTopology(const Tree<OtherRootNodeType> & other) const
```

AST · строки 1958–1961

```
1960 Возвращает mRoot.hasSameTopology(other.root())
```

<a id="sym-1876738"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalLeafBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1966 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalLeafBoundingBox(CoordBBox & bbox) const
```

AST · строки 1966–1975

```
1968 Вызывает bbox.reset()
1970 Если (this->empty())
1970   Возвращает false
1972 Вызывает mRoot.evalActiveBoundingBox(bbox, false)
1974 Возвращает !bbox.empty()
```

<a id="sym-1876739"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalActiveVoxelBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1979 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalActiveVoxelBoundingBox(CoordBBox & bbox) const
```

AST · строки 1979–1988

```
1981 Вызывает bbox.reset()
1983 Если (this->empty())
1983   Возвращает false
1985 Вызывает mRoot.evalActiveBoundingBox(bbox, true)
1987 Возвращает !bbox.empty()
```

<a id="sym-1876740"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalActiveVoxelDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 1993 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalActiveVoxelDim(Coord & dim) const
```

AST · строки 1993–1999

```
1995 Объявляет — CoordBBox bbox;
1996 Объявляет — bool notEmpty = this->evalActiveVoxelBoundingBox(bbox);
1997 Записывает в dim значение bbox.extents()
1998 Возвращает notEmpty
```

<a id="sym-1876741"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalLeafDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 2004 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::Tree::evalLeafDim(Coord & dim) const
```

AST · строки 2004–2010

```
2006 Объявляет — CoordBBox bbox;
2007 Объявляет — bool notEmpty = this->evalLeafBoundingBox(bbox);
2008 Записывает в dim значение bbox.extents()
2009 Возвращает notEmpty
```

<a id="sym-1876742"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::getNodeLog2Dims

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 2015 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::getNodeLog2Dims(std::vector<Index> & dims)
```

AST · строки 2015–2019

```
2017 Вызывает dims.clear()
2018 Вызывает RootNodeType::getNodeLog2Dims(dims)
```

<a id="sym-1876743"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 2024 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::Tree::print(std::ostream & os,int verboseLevel) const
```

AST · строки 2024–2155

```
2026 Если (verboseLevel <= 0)
2026   Завершает вызов без значения
2029 Операция — struct OnExit { std::ostream& os; std::streamsize savedPrecision; OnExit(std::ostream& _os): os(_os), savedPrecision(os.precision()) {} ~OnExit() { os.precision(savedPrecision); } }
2035 Объявляет — OnExit restorePrecision(os);
2037 Объявляет — std::vector<Index> dims;
2038 Вызывает Tree::getNodeLog2Dims(dims)
2040 Операция — os << "Information about Tree:\n" << "  Type: " << this->type() << "\n"
2043 Операция — os << "  Configuration:\n"
2045 Если (verboseLevel <= 1)
2047   Операция — os << "    Root(" << mRoot.getTableSize() << ")"
2048   Если (dims.size() > 1)
2049     Цикл — for (size_t i = 1, N = dims.size() - 1; i < N; ++i)
2050       Операция — os << ", Internal(" << (1 << dims[i]) << "^3)"
2052     Операция — os << ", Leaf(" << (1 << dims.back()) << "^3)\n"
2054   Операция — os << "  Background value: " << mRoot.background() << "\n"
2055   Завершает вызов без значения
2060 Объявляет — ValueType minVal = zeroVal<ValueType>(), maxVal = zeroVal<ValueType>();
2061 Если (verboseLevel > 3)
2063   Объявляет — const math::MinMax<ValueType> extrema = tools::minMax(*this);
2064   Записывает в minVal значение extrema.min()
2065   Записывает в maxVal значение extrema.max()
2068 Объявляет — const auto nodeCount = this->nodeCount();
2069 Объявляет — const Index64 leafCount = nodeCount.front();
2070 Вызывает OPENVDB_ASSERT(dims.size() == nodeCount.size())
2072 Объявляет — Index64 totalNodeCount = 0;
2073 Цикл — for (size_t i = 0; i < nodeCount.size(); ++i)
2073   Обновляет totalNodeCount операцией += с nodeCount[i]
2076 Операция — os << "    Root(1 x " << mRoot.getTableSize() << ")"
2077 Если (dims.size() >= 2)
2078   Цикл — for (size_t i = 1, N = dims.size() - 1; i < N; ++i)
2079     Операция — os << ", Internal(" << util::formattedInt(nodeCount[N - i])
2080     Операция — os << " x " << (1 << dims[i]) << "^3)"
2082   Операция — os << ", Leaf(" << util::formattedInt(leafCount)
2083   Операция — os << " x " << (1 << dims.back()) << "^3)\n"
2085 Операция — os << "  Background value: " << mRoot.background() << "\n"
2089 Если (verboseLevel > 3)
2090   Операция — os << "  Min value: " << minVal << "\n"
2091   Операция — os << "  Max value: " << maxVal << "\n"
2094 Объявляет — const Index64 numActiveVoxels = this->activeVoxelCount(), numActiveLeafVoxels = this->activeLeafVoxelCount(), numActiveTiles = this->activeTileCount();
2099 Операция — os << "  Number of active voxels:       " << util::formattedInt(numActiveVoxels) << "\n"
2100 Операция — os << "  Number of active tiles:        " << util::formattedInt(numActiveTiles) << "\n"
2102 Объявляет — Coord dim(0, 0, 0);
2103 Объявляет — Index64 totalVoxels = 0;
2104 Если (numActiveVoxels)
2105   Объявляет — CoordBBox bbox;
2106   Вызывает this->evalActiveVoxelBoundingBox(bbox)
2107   Записывает в dim значение bbox.extents()
2108   Записывает в totalVoxels значение dim.x() * uint64_t(dim.y()) * dim.z()
2110   Операция — os << "  Bounding box of active voxels: " << bbox << "\n"
2111   Операция — os << "  Dimensions of active voxels:   " << dim[0] << " x " << dim[1] << " x " << dim[2] << "\n"
2114   Объявляет — const double activeRatio = (100.0 * double(numActiveVoxels)) / double(totalVoxels);
2115   Операция — os << "  Percentage of active voxels:   " << std::setprecision(3) << activeRatio << "%\n"
2117   Если (leafCount > 0)
2118     Объявляет — const double fillRatio = (100.0 * double(numActiveLeafVoxels)) / (double(leafCount) * double(LeafNodeType::NUM_VOXELS));
2120     Операция — os << "  Average leaf node fill ratio:  " << fillRatio << "%\n"
2123   Если (verboseLevel > 2)
2124     Объявляет — Index64 sum = 0;
2125     Цикл — for (auto it = this->cbeginLeaf(); it; ++it)
2125       Если (!it->isAllocated())
2125         Операция — ++sum
2126     Операция — os << "  Number of unallocated nodes:   " << util::formattedInt(sum) << " (" << (100.0 * double(sum) / double(totalNodeCount)) << "%)\n"
2130 Иначе
2131   Операция — os << "  Tree is empty!\n"
2133 Операция — os << std::flush
2135 Если (verboseLevel == 2)
2135   Завершает вызов без значения
2138 Объявляет — const Index64 actualMem = this->memUsage(), denseMem = sizeof(ValueType) * totalVoxels, voxelsMem = sizeof(ValueType) * numActiveLeafVoxels;
2144 Операция — os << "Memory footprint:\n"
2145 Вызывает util::printBytes(os, actualMem, "  Actual:             ")
2146 Вызывает util::printBytes(os, voxelsMem, "  Active leaf voxels: ")
2148 Если (numActiveVoxels)
2149   Вызывает util::printBytes(os, denseMem, "  Dense equivalent:   ")
2150   Операция — os << "  Actual footprint is " << (100.0 * double(actualMem) / double(denseMem)) << "% of an equivalent dense volume\n"
2152   Операция — os << "  Leaf voxel footprint is " << (100.0 * double(voxelsMem) / double(actualMem)) << "% of actual footprint\n"
```

<a id="sym-1876744"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::print::OnExit::OnExit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 2032 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::Tree::print::OnExit::OnExit(std::ostream & _os)
```

AST · строки 2032–2032

```
2032 Инициализирует — : os(_os), savedPrecision(os.precision())
2032 Пустое тело функции.
```

<a id="sym-1876745"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::Tree::print::OnExit::~OnExit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/Tree.h, строка 2033 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::Tree::print::OnExit::~OnExit()
```

Передаёт управление os.precision с аргументами savedPrecision. Сам вызов записан как отдельная инструкция.

AST · строки 2033–2033

```
2033 Вызывает os.precision(savedPrecision)
```

<a id="sym-1876746"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::getChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 62 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::getChild(const IterT &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 62–62

```
62 Возвращает nullptr
```

<a id="sym-1876747"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 69 · function

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin(NodeT & node)
```

Возвращает результат node.beginChildOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает node.beginChildOn()
```

<a id="sym-1876748"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::getChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 70 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::getChild(const IterT & iter)
```

AST · строки 70–72

```
71 Возвращает &iter.getValue()
```

<a id="sym-1876749"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 82 · function

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin(const NodeT & node)
```

Возвращает результат node.cbeginChildOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает node.cbeginChildOn()
```

<a id="sym-1876750"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::getChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 83 · function

```
const ChildT * openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::getChild(const IterT & iter)
```

AST · строки 83–85

```
84 Возвращает &iter.getValue()
```

<a id="sym-1876751"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 95 · function

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin(NodeT & node)
```

Возвращает результат node.beginChildOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает node.beginChildOff()
```

<a id="sym-1876752"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 105 · function

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin(const NodeT & node)
```

Возвращает результат node.cbeginChildOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает node.cbeginChildOff()
```

<a id="sym-1876753"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 115 · function

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin(NodeT & node)
```

Возвращает результат node.beginChildAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает node.beginChildAll()
```

<a id="sym-1876754"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::getChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 116 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::getChild(const IterT & iter)
```

AST · строки 116–119

```
117 Объявляет — typename IterT::NonConstValueType val;
118 Возвращает iter.probeChild(val)
```

<a id="sym-1876755"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 129 · function

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin(const NodeT & node)
```

Возвращает результат node.cbeginChildAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает node.cbeginChildAll()
```

<a id="sym-1876756"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::getChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 130 · function

```
ChildT * openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::getChild(const IterT & iter)
```

AST · строки 130–133

```
131 Объявляет — typename IterT::NonConstValueType val;
132 Возвращает iter.probeChild(val)
```

<a id="sym-1876757"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 143 · function

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin(NodeT & node)
```

Возвращает результат node.beginValueOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает node.beginValueOn()
```

<a id="sym-1876758"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 153 · function

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin(const NodeT & node)
```

Возвращает результат node.cbeginValueOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает node.cbeginValueOn()
```

<a id="sym-1876759"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 163 · function

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin(NodeT & node)
```

Возвращает результат node.beginValueOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает node.beginValueOff()
```

<a id="sym-1876760"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 173 · function

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin(const NodeT & node)
```

Возвращает результат node.cbeginValueOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает node.cbeginValueOff()
```

<a id="sym-1876761"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 183 · function

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin(NodeT & node)
```

Возвращает результат node.beginValueAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает node.beginValueAll()
```

<a id="sym-1876762"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 193 · function

```
IterT openvdb::OPENVDB_VERSION_NAME::tree::IterTraits::begin(const NodeT & node)
```

Возвращает результат node.cbeginValueAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает node.cbeginValueAll()
```

<a id="sym-1876763"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::IterListItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 239 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::IterListItem(PrevItemT * prev)
```

AST · строки 239–239

```
239 Инициализирует — : mNext(this), mPrev(prev)
239 Пустое тело функции.
```

<a id="sym-1876764"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::IterListItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 241 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::IterListItem(const IterListItem & other)
```

AST · строки 241–242

```
241 Инициализирует — : mIter(other.mIter), mNext(other.mNext), mPrev(nullptr)
242 Пустое тело функции.
```

<a id="sym-1876765"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 243 · function

```
IterListItem & openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::operator =(const IterListItem & other)
```

Границы Ctags · строки 243–251

```
245 Если (&other != this)
246   Записывает в mIter значение other.mIter
247   Записывает в mNext значение other.mNext
248   Записывает в mPrev значение nullptr
250 Возвращает *this
```

<a id="sym-1876766"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::updateBackPointers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 253 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::updateBackPointers(PrevItemT * prev)
```

AST · строки 253–253

```
253 Записывает в mPrev значение prev
253 Вызывает mNext.updateBackPointers(this)
```

<a id="sym-1876767"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 255 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setIter(const IterT & iter)
```

Выполняет присваивание mIter из iter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–255

```
255 Записывает в mIter значение iter
```

<a id="sym-1876768"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 257 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setIter(const OtherIterT & iter)
```

Передаёт управление mNext.setIter с аргументами iter. Сам вызов записан как отдельная инструкция.

AST · строки 257–257

```
257 Вызывает mNext.setIter(iter)
```

<a id="sym-1876769"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 260 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getNode(Index lvl,NodeT * & node) const
```

AST · строки 260–263

```
262 Записывает в node значение (lvl <= Level) ? mIter.getParentNode() : nullptr
```

<a id="sym-1876770"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 266 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getNode(Index lvl,OtherNodeT * & node) const
```

Передаёт управление mNext.getNode с аргументами lvl, node. Сам вызов записан как отдельная инструкция.

AST · строки 266–266

```
266 Вызывает mNext.getNode(lvl, node)
```

<a id="sym-1876771"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::initLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 274 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::initLevel(Index lvl,OtherIterListItemT & otherListItem)
```

AST · строки 274–284

```
276 Если (lvl == Level)
277   Объявляет — const NodeT* node = nullptr;
278   Вызывает otherListItem.getNode(lvl, node)
279   Записывает в mIter значение (node == nullptr) ? IterT() : ITraits::begin(*const_cast<NodeT*>(node))
280 Иначе
282   Вызывает mNext.initLevel(lvl, otherListItem)
```

<a id="sym-1876772"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 287 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::pos(Index lvl) const
```

AST · строки 287–287

```
287 Возвращает (lvl == Level) ? mIter.pos() : mNext.pos(lvl)
```

<a id="sym-1876773"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 290 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::test(Index lvl) const
```

AST · строки 290–290

```
290 Возвращает (lvl == Level) ? mIter.test() : mNext.test(lvl)
```

<a id="sym-1876774"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 293 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::next(Index lvl)
```

AST · строки 293–293

```
293 Возвращает (lvl == Level) ? mIter.next() : mNext.next(lvl)
```

<a id="sym-1876775"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::down

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 297 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::down(Index lvl)
```

AST · строки 297–306

```
299 Если (lvl == Level && mPrev != nullptr && mIter)
300   Если (ChildT* child = ITraits::template getChild<ChildT>(mIter))
301     Вызывает mPrev->setIter(PrevItemT::ITraits::begin(*child))
302     Возвращает true
305 Возвращает (lvl > Level) ? mNext.down(lvl) : false
```

<a id="sym-1876776"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 310 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getCoord(Index lvl) const
```

AST · строки 310–313

```
312 Возвращает (lvl == Level) ? mIter.getCoord() : mNext.getCoord(lvl)
```

<a id="sym-1876777"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getChildDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 314 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getChildDim(Index lvl) const
```

AST · строки 314–317

```
316 Возвращает (lvl == Level) ? NodeT::getChildDim() : mNext.getChildDim(lvl)
```

<a id="sym-1876778"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 319 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getVoxelCount(Index lvl) const
```

AST · строки 319–322

```
321 Возвращает (lvl == Level) ? ChildT::NUM_VOXELS : mNext.getVoxelCount(lvl)
```

<a id="sym-1876779"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 325 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::isValueOn(Index lvl) const
```

AST · строки 325–328

```
327 Возвращает (lvl == Level) ? mIter.isValueOn() : mNext.isValueOn(lvl)
```

<a id="sym-1876780"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 331 · function

```
const NCValueT & openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getValue(Index lvl) const
```

Границы Ctags · строки 331–335

```
333 Если (lvl == Level)
333   Возвращает mIter.getValue()
334 Возвращает mNext.getValue(lvl)
```

<a id="sym-1876781"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 340 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValue(Index lvl,const NCValueT & val) const
```

AST · строки 340–343

```
342 Если (lvl == Level)
342   Вызывает mIter.setValue(val)
342 Иначе
342   Вызывает mNext.setValue(lvl, val)
```

<a id="sym-1876782"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 347 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValueOn(Index lvl,bool on=true) const
```

AST · строки 347–350

```
349 Если (lvl == Level)
349   Вызывает mIter.setValueOn(on)
349 Иначе
349   Вызывает mNext.setValueOn(lvl, on)
```

<a id="sym-1876783"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 354 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValueOff(Index lvl) const
```

AST · строки 354–357

```
356 Если (lvl == Level)
356   Вызывает mIter.setValueOff()
356 Иначе
356   Вызывает mNext.setValueOff(lvl)
```

<a id="sym-1876784"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 362 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::modifyValue(Index lvl,const ModifyOp & op) const
```

AST · строки 362–365

```
364 Если (lvl == Level)
364   Вызывает mIter.modifyValue(op)
364 Иначе
364   Вызывает mNext.modifyValue(lvl, op)
```

<a id="sym-1876785"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::IterListItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 400 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::IterListItem(PrevItemT *)
```

AST · строки 400–400

```
400 Инициализирует — : mNext(this), mPrev(nullptr)
400 Пустое тело функции.
```

<a id="sym-1876786"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::IterListItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 402 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::IterListItem(const IterListItem & other)
```

AST · строки 402–403

```
402 Инициализирует — : mIter(other.mIter), mNext(other.mNext), mPrev(nullptr)
403 Пустое тело функции.
```

<a id="sym-1876787"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 404 · function

```
IterListItem & openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::operator =(const IterListItem & other)
```

Границы Ctags · строки 404–412

```
406 Если (&other != this)
407   Записывает в mIter значение other.mIter
408   Записывает в mNext значение other.mNext
409   Записывает в mPrev значение nullptr
411 Возвращает *this
```

<a id="sym-1876788"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::updateBackPointers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 414 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::updateBackPointers(PrevItemT * =nullptr)
```

Границы Ctags · строки 414–417

```
416 Записывает в mPrev значение nullptr
416 Вызывает mNext.updateBackPointers(this)
```

<a id="sym-1876789"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 419 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setIter(const IterT & iter)
```

Выполняет присваивание mIter из iter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 419–419

```
419 Записывает в mIter значение iter
```

<a id="sym-1876790"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 421 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setIter(const OtherIterT & iter)
```

Передаёт управление mNext.setIter с аргументами iter. Сам вызов записан как отдельная инструкция.

AST · строки 421–421

```
421 Вызывает mNext.setIter(iter)
```

<a id="sym-1876791"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 423 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getNode(Index lvl,NodeT * & node) const
```

AST · строки 423–426

```
425 Записывает в node значение (lvl == 0) ? mIter.getParentNode() : nullptr
```

<a id="sym-1876792"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 428 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getNode(Index lvl,OtherNodeT * & node) const
```

Передаёт управление mNext.getNode с аргументами lvl, node. Сам вызов записан как отдельная инструкция.

AST · строки 428–428

```
428 Вызывает mNext.getNode(lvl, node)
```

<a id="sym-1876793"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::initLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 431 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::initLevel(Index lvl,OtherIterListItemT & otherListItem)
```

AST · строки 431–440

```
433 Если (lvl == 0)
434   Объявляет — const NodeT* node = nullptr;
435   Вызывает otherListItem.getNode(lvl, node)
436   Записывает в mIter значение (node == nullptr) ? IterT() : ITraits::begin(*const_cast<NodeT*>(node))
437 Иначе
438   Вызывает mNext.initLevel(lvl, otherListItem)
```

<a id="sym-1876794"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 442 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::pos(Index lvl) const
```

AST · строки 442–442

```
442 Возвращает (lvl == 0) ? mIter.pos() : mNext.pos(lvl)
```

<a id="sym-1876795"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 444 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::test(Index lvl) const
```

AST · строки 444–444

```
444 Возвращает (lvl == 0) ? mIter.test() : mNext.test(lvl)
```

<a id="sym-1876796"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 446 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::next(Index lvl)
```

AST · строки 446–446

```
446 Возвращает (lvl == 0) ? mIter.next() : mNext.next(lvl)
```

<a id="sym-1876797"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::down

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 448 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::down(Index lvl)
```

AST · строки 448–448

```
448 Возвращает (lvl == 0) ? false : mNext.down(lvl)
```

<a id="sym-1876798"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 450 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getCoord(Index lvl) const
```

AST · строки 450–453

```
452 Возвращает (lvl == 0) ? mIter.getCoord() : mNext.getCoord(lvl)
```

<a id="sym-1876799"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getChildDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 454 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getChildDim(Index lvl) const
```

AST · строки 454–457

```
456 Возвращает (lvl == 0) ? NodeT::getChildDim() : mNext.getChildDim(lvl)
```

<a id="sym-1876800"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 459 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getVoxelCount(Index lvl) const
```

AST · строки 459–462

```
461 Возвращает (lvl == 0) ? 1 : mNext.getVoxelCount(lvl)
```

<a id="sym-1876801"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 464 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::isValueOn(Index lvl) const
```

AST · строки 464–467

```
466 Возвращает (lvl == 0) ? mIter.isValueOn() : mNext.isValueOn(lvl)
```

<a id="sym-1876802"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 469 · function

```
const NCValueT & openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getValue(Index lvl) const
```

Границы Ctags · строки 469–473

```
471 Если (lvl == 0)
471   Возвращает mIter.getValue()
472 Возвращает mNext.getValue(lvl)
```

<a id="sym-1876803"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 475 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValue(Index lvl,const NCValueT & val) const
```

AST · строки 475–478

```
477 Если (lvl == 0)
477   Вызывает mIter.setValue(val)
477 Иначе
477   Вызывает mNext.setValue(lvl, val)
```

<a id="sym-1876804"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 479 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValueOn(Index lvl,bool on=true) const
```

AST · строки 479–482

```
481 Если (lvl == 0)
481   Вызывает mIter.setValueOn(on)
481 Иначе
481   Вызывает mNext.setValueOn(lvl, on)
```

<a id="sym-1876805"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 483 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValueOff(Index lvl) const
```

AST · строки 483–486

```
485 Если (lvl == 0)
485   Вызывает mIter.setValueOff()
485 Иначе
485   Вызывает mNext.setValueOff(lvl)
```

<a id="sym-1876806"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 489 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::modifyValue(Index lvl,const ModifyOp & op) const
```

AST · строки 489–492

```
491 Если (lvl == 0)
491   Вызывает mIter.modifyValue(op)
491 Иначе
491   Вызывает mNext.modifyValue(lvl, op)
```

<a id="sym-1876807"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::IterListItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 530 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::IterListItem(PrevItemT * prev)
```

AST · строки 530–530

```
530 Инициализирует — : mPrev(prev)
530 Пустое тело функции.
```

<a id="sym-1876808"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::IterListItem

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 532 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::IterListItem(const IterListItem & other)
```

AST · строки 532–532

```
532 Инициализирует — : mIter(other.mIter), mPrev(nullptr)
532 Пустое тело функции.
```

<a id="sym-1876809"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 533 · function

```
IterListItem & openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::operator =(const IterListItem & other)
```

Границы Ctags · строки 533–540

```
535 Если (&other != this)
536   Записывает в mIter значение other.mIter
537   Записывает в mPrev значение nullptr
539 Возвращает *this
```

<a id="sym-1876810"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::updateBackPointers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 542 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::updateBackPointers(PrevItemT * prev)
```

Выполняет присваивание mPrev из prev. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 542–542

```
542 Записывает в mPrev значение prev
```

<a id="sym-1876811"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 547 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setIter(const IterT & iter)
```

Выполняет присваивание mIter из iter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 547–547

```
547 Записывает в mIter значение iter
```

<a id="sym-1876812"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 549 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getNode(Index lvl,NodeT * & node) const
```

AST · строки 549–552

```
551 Записывает в node значение (lvl <= Level) ? mIter.getParentNode() : nullptr
```

<a id="sym-1876813"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::initLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 555 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::initLevel(Index lvl,OtherIterListItemT & otherListItem)
```

AST · строки 555–562

```
557 Если (lvl == Level)
558   Объявляет — const NodeT* node = nullptr;
559   Вызывает otherListItem.getNode(lvl, node)
560   Записывает в mIter значение (node == nullptr) ? IterT() : ITraits::begin(*const_cast<NodeT*>(node))
```

<a id="sym-1876814"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 564 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::pos(Index lvl) const
```

AST · строки 564–564

```
564 Возвращает (lvl == Level) ? mIter.pos() : Index(-1)
```

<a id="sym-1876815"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 566 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::test(Index lvl) const
```

AST · строки 566–566

```
566 Возвращает (lvl == Level) ? mIter.test() : false
```

<a id="sym-1876816"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 568 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::next(Index lvl)
```

AST · строки 568–568

```
568 Возвращает (lvl == Level) ? mIter.next() : false
```

<a id="sym-1876817"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::down

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 570 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::down(Index lvl)
```

AST · строки 570–579

```
572 Если (lvl == Level && mPrev != nullptr && mIter)
573   Если (ChildT* child = ITraits::template getChild<ChildT>(mIter))
574     Вызывает mPrev->setIter(PrevItemT::ITraits::begin(*child))
575     Возвращает true
578 Возвращает false
```

<a id="sym-1876818"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 581 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getCoord(Index lvl) const
```

AST · строки 581–581

```
581 Возвращает (lvl == Level) ? mIter.getCoord() : Coord()
```

<a id="sym-1876819"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getChildDim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 582 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getChildDim(Index lvl) const
```

AST · строки 582–582

```
582 Возвращает (lvl == Level) ? NodeT::getChildDim() : 0
```

<a id="sym-1876820"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 583 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getVoxelCount(Index lvl) const
```

AST · строки 583–583

```
583 Возвращает (lvl == Level) ? ChildT::NUM_VOXELS : 0
```

<a id="sym-1876821"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 585 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::isValueOn(Index lvl) const
```

AST · строки 585–585

```
585 Возвращает (lvl == Level) ? mIter.isValueOn() : false
```

<a id="sym-1876822"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 587 · function

```
const NCValueT & openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::getValue(Index lvl) const
```

Границы Ctags · строки 587–592

```
589 Вызывает OPENVDB_ASSERT(lvl == Level)
590 Операция — (void)lvl
591 Возвращает mIter.getValue()
```

<a id="sym-1876823"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 594 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValue(Index lvl,const NCValueT & val) const
```

AST · строки 594–594

```
594 Если (lvl == Level)
594   Вызывает mIter.setValue(val)
```

<a id="sym-1876824"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 595 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValueOn(Index lvl,bool on=true) const
```

AST · строки 595–595

```
595 Если (lvl == Level)
595   Вызывает mIter.setValueOn(on)
```

<a id="sym-1876825"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 596 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::setValueOff(Index lvl) const
```

AST · строки 596–596

```
596 Если (lvl == Level)
596   Вызывает mIter.setValueOff()
```

<a id="sym-1876826"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 599 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IterListItem::modifyValue(Index lvl,const ModifyOp & op) const
```

AST · строки 599–602

```
601 Если (lvl == Level)
601   Вызывает mIter.modifyValue(op)
```

<a id="sym-1876827"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::TreeValueIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 629 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::TreeValueIteratorBase(TreeT &)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876859)

<a id="sym-1876828"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::TreeValueIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 631 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::TreeValueIteratorBase(const TreeValueIteratorBase & other)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876860)

<a id="sym-1876829"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 632 · prototype

```
TreeValueIteratorBase & openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::operator =(const TreeValueIteratorBase & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1876830"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::setMinDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 635 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::setMinDepth(Index minDepth)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876862)

Комментарий исходника

```
Specify the depth of the highest level of the tree to which to ascend (depth 0 = root).
```

<a id="sym-1876831"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getMinDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 637 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getMinDepth() const
```

AST · строки 637–637

```
637 Возвращает ROOT_LEVEL - Index(mMaxLevel)
```

<a id="sym-1876832"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::setMaxDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 639 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::setMaxDepth(Index maxDepth)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876863)

Комментарий исходника

```
Specify the depth of the lowest level of the tree to which to descend (depth 0 = root).
```

<a id="sym-1876833"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getMaxDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 641 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getMaxDepth() const
```

AST · строки 641–641

```
641 Возвращает ROOT_LEVEL - Index(mMinLevel)
```

<a id="sym-1876834"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 645 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::test() const
```

Возвращает результат mValueIterList.test с аргументами mLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–645

```
645 Возвращает mValueIterList.test(mLevel)
```

<a id="sym-1876835"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 646 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::operator bool() const
```

Возвращает результат this->test без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 646–646

```
646 Возвращает this->test()
```

<a id="sym-1876836"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 651 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::next()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876864)

Комментарий исходника

```
@brief Advance to the next tile or voxel value.
Return @c true if this iterator is not yet exhausted.
```

<a id="sym-1876837"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 653 · function

```
TreeValueIteratorBase & openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::operator ++()
```

Границы Ctags · строки 653–653

```
653 Вызывает this->next()
653 Возвращает *this
```

<a id="sym-1876838"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 657 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getLevel() const
```

AST · строки 657–657

```
657 Возвращает mLevel
```

<a id="sym-1876839"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 660 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getDepth() const
```

AST · строки 660–660

```
660 Возвращает ROOT_LEVEL - mLevel
```

<a id="sym-1876840"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getLeafDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 661 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getLeafDepth()
```

AST · строки 661–661

```
661 Возвращает LEAF_DEPTH
```

<a id="sym-1876841"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 668 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getNode(NodeType * & node) const
```

Передаёт управление mValueIterList.getNode с аргументами mLevel, node. Сам вызов записан как отдельная инструкция.

AST · строки 668–668

```
668 Вызывает mValueIterList.getNode(mLevel, node)
```

<a id="sym-1876842"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 672 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getCoord() const
```

Возвращает результат mValueIterList.getCoord с аргументами mLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 672–672

```
672 Возвращает mValueIterList.getCoord(mLevel)
```

<a id="sym-1876843"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 676 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getBoundingBox(CoordBBox &) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876866)

Комментарий исходника

```
@brief Return in @a bbox the axis-aligned bounding box of
the voxel or tile to which this iterator is currently pointing.
@return false if the bounding box is empty.
```

<a id="sym-1876844"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 679 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getBoundingBox() const
```

AST · строки 679–679

```
679 Объявляет — CoordBBox b;
679 Вызывает this->getBoundingBox(b)
679 Возвращает b
```

<a id="sym-1876845"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 682 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getVoxelCount() const
```

Возвращает результат mValueIterList.getVoxelCount с аргументами mLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–682

```
682 Возвращает mValueIterList.getVoxelCount(mLevel)
```

<a id="sym-1876846"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::isTileValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 685 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::isTileValue() const
```

AST · строки 685–685

```
685 Возвращает mLevel != 0 && this->test()
```

<a id="sym-1876847"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::isVoxelValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 687 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::isVoxelValue() const
```

AST · строки 687–687

```
687 Возвращает mLevel == 0 && this->test()
```

<a id="sym-1876848"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 689 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::isValueOn() const
```

Возвращает результат mValueIterList.isValueOn с аргументами mLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 689–689

```
689 Возвращает mValueIterList.isValueOn(mLevel)
```

<a id="sym-1876849"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 693 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getValue() const
```

Возвращает результат mValueIterList.getValue с аргументами mLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 693–693

```
693 Возвращает mValueIterList.getValue(mLevel)
```

<a id="sym-1876850"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 694 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::operator *() const
```

Возвращает результат this->getValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 694–694

```
694 Возвращает this->getValue()
```

<a id="sym-1876851"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::operator ->

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 695 · function

```
const ValueT * openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::operator ->() const
```

AST с фрагментами · строки 695–695

```
695 Возвращает &(this->operator*())
```

<a id="sym-1876852"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 700 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::setValue(const ValueT & val) const
```

Передаёт управление mValueIterList.setValue с аргументами mLevel, val. Сам вызов записан как отдельная инструкция.

AST · строки 700–700

```
700 Вызывает mValueIterList.setValue(mLevel, val)
```

<a id="sym-1876853"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 703 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::setActiveState(bool on) const
```

Передаёт управление mValueIterList.setValueOn с аргументами mLevel, on. Сам вызов записан как отдельная инструкция.

AST · строки 703–703

```
703 Вызывает mValueIterList.setValueOn(mLevel, on)
```

<a id="sym-1876854"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 705 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::setValueOff() const
```

Передаёт управление mValueIterList.setValueOff с аргументами mLevel. Сам вызов записан как отдельная инструкция.

AST · строки 705–705

```
705 Вызывает mValueIterList.setValueOff(mLevel)
```

<a id="sym-1876855"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 713 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::modifyValue(const ModifyOp & op) const
```

Передаёт управление mValueIterList.modifyValue с аргументами mLevel, op. Сам вызов записан как отдельная инструкция.

AST · строки 713–713

```
713 Вызывает mValueIterList.modifyValue(mLevel, op)
```

<a id="sym-1876856"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 716 · function

```
TreeT * openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getTree() const
```

AST · строки 716–716

```
716 Возвращает mTree
```

<a id="sym-1876857"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::summary

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 719 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::summary() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876867)

Комментарий исходника

```
Return a string (for debugging, mainly) describing this iterator's current state.
```

<a id="sym-1876858"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::advance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 722 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::advance(bool dontIncrement=false)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876865)

<a id="sym-1876859"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::TreeValueIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 738 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::TreeValueIteratorBase(TreeT & tree)
```

AST · строки 738–749

```
738 Инициализирует — : mChildIterList(nullptr), mValueIterList(nullptr), mLevel(ROOT_LEVEL), mMinLevel(int(LEAF_LEVEL)), mMaxLevel(int(ROOT_LEVEL)), mTree(&tree)
746 Вызывает mChildIterList.setIter(IterTraits<NodeT, ChildOnIterT>::begin(tree.root()))
747 Вызывает mValueIterList.setIter(IterTraits<NodeT, ValueIterT>::begin(tree.root()))
748 Вызывает this->advance(/*dontIncrement=*/true)
```

<a id="sym-1876860"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::TreeValueIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 754 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::TreeValueIteratorBase(const TreeValueIteratorBase & other)
```

AST · строки 754–764

```
754 Инициализирует — : mChildIterList(other.mChildIterList), mValueIterList(other.mValueIterList), mLevel(other.mLevel), mMinLevel(other.mMinLevel), mMaxLevel(other.mMaxLevel), mTree(other.mTree)
762 Вызывает mChildIterList.updateBackPointers()
763 Вызывает mValueIterList.updateBackPointers()
```

<a id="sym-1876861"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 769 · function

```
TreeValueIteratorBase<TreeT,ValueIterT> & openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::operator =(const TreeValueIteratorBase & other)
```

AST · строки 769–782

```
771 Если (&other != this)
772   Записывает в mChildIterList значение other.mChildIterList
773   Записывает в mValueIterList значение other.mValueIterList
774   Записывает в mLevel значение other.mLevel
775   Записывает в mMinLevel значение other.mMinLevel
776   Записывает в mMaxLevel значение other.mMaxLevel
777   Записывает в mTree значение other.mTree
778   Вызывает mChildIterList.updateBackPointers()
779   Вызывает mValueIterList.updateBackPointers()
781 Возвращает *this
```

<a id="sym-1876862"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::setMinDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 787 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::setMinDepth(Index minDepth)
```

AST · строки 787–791

```
789 Записывает в mMaxLevel значение int(ROOT_LEVEL - minDepth)
790 Если (int(mLevel) > mMaxLevel)
790   Вызывает this->next()
```

<a id="sym-1876863"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::setMaxDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 796 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::setMaxDepth(Index maxDepth)
```

AST · строки 796–801

```
799 Записывает в mMinLevel значение int(ROOT_LEVEL - std::min(maxDepth, this->getLeafDepth()))
800 Если (int(mLevel) < mMinLevel)
800   Вызывает this->next()
```

<a id="sym-1876864"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 806 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::next()
```

AST · строки 806–812

```
808 Тело цикла — do
809   Если (!this->advance())
809     Возвращает false
808 Условие продолжения — (int(mLevel) < mMinLevel || int(mLevel) > mMaxLevel)
811 Возвращает true
```

<a id="sym-1876865"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::advance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 817 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::advance(bool dontIncrement)
```

AST с фрагментами · строки 817–890

```
819 Объявляет — bool recurse = false;
820 Тело цикла — do
821   Записывает в recurse значение false
822   Объявляет — Index vPos = mValueIterList.pos(mLevel), cPos = mChildIterList.pos(mLevel);
825   Если (vPos == cPos && mChildIterList.test(mLevel))
827     Вызывает mValueIterList.next(mLevel)
828     Записывает в vPos значение mValueIterList.pos(mLevel)
830   Если (vPos < cPos)
831     Если (dontIncrement)
831       Возвращает true
832     Если (mValueIterList.next(mLevel))
833       Если (mValueIterList.pos(mLevel) == cPos && mChildIterList.test(mLevel))
836         Вызывает mValueIterList.next(mLevel)
839       Если (mValueIterList.pos(mLevel) < cPos)
839         Возвращает true
841   Иначе
843     Если (!dontIncrement)
843       Вызывает mChildIterList.next(mLevel)
845   Ветка препроцессора — #ifdef DEBUG_TREE_VALUE_ITERATOR
846     Операция — std::cout << "\n" << this->summary() << std::flush
850   Цикл с условием — while (mChildIterList.pos(mLevel) < mValueIterList.pos(mLevel))
851     Ветка препроцессора — #ifdef ENABLE_TREE_VALUE_DEPTH_BOUND_OPTIMIZATION
852       Если (int(mLevel) == mMinLevel)
855         Вызывает mChildIterList.next(mLevel)
856         Если (mValueIterList.pos(mLevel) == mChildIterList.pos(mLevel) && mChildIterList.test(mLevel))
861           Вызывает mValueIterList.next(mLevel)
863       Фрагмент с неоднозначным синтаксисом — else
865     Если (mChildIterList.down(mLevel))
866       Операция — --mLevel
867       Вызывает mValueIterList.initLevel(mLevel, mChildIterList)
868       Если (mValueIterList.pos(mLevel) == mChildIterList.pos(mLevel) && mChildIterList.test(mLevel))
873         Вызывает mValueIterList.next(mLevel)
875     Иначе
875       Выходит из ближайшего цикла или switch — break;
876     Ветка препроцессора — #ifdef DEBUG_TREE_VALUE_ITERATOR
877       Операция — std::cout << "\n" << this->summary() << std::flush
881   Цикл с условием — while (!mChildIterList.test(mLevel) && !mValueIterList.test(mLevel))
882     Если (mLevel == ROOT_LEVEL)
882       Возвращает false
883     Операция — ++mLevel
884     Вызывает mChildIterList.next(mLevel)
885     Записывает в dontIncrement значение true
886     Записывает в recurse значение true
820 Условие продолжения — (recurse)
889 Возвращает true
```

<a id="sym-1876866"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 895 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::getBoundingBox(CoordBBox & bbox) const
```

AST · строки 895–904

```
897 Если (!this->test())
898   Записывает в bbox значение CoordBBox()
899   Возвращает false
901 Записывает в bbox.min() значение mValueIterList.getCoord(mLevel)
902 Записывает в bbox.max() значение bbox.min().offsetBy(mValueIterList.getChildDim(mLevel) - 1)
903 Возвращает true
```

<a id="sym-1876867"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::summary

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 909 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tree::TreeValueIteratorBase::summary() const
```

AST · строки 909–928

```
911 Объявляет — std::ostringstream ostr;
912 Цикл — for (int lvl = int(ROOT_LEVEL); lvl >= 0 && lvl >= int(mLevel); --lvl)
913   Если (lvl == 0)
913     Операция — ostr << "leaf"
914   Иначе
914     Если (lvl == int(ROOT_LEVEL))
914       Операция — ostr << "root"
915     Иначе
915       Операция — ostr << "int" << (ROOT_LEVEL - lvl)
916   Операция — ostr << " v" << mValueIterList.pos(lvl) << " c" << mChildIterList.pos(lvl)
918   Если (lvl > int(mLevel))
918     Операция — ostr << " / "
920 Если (this->test() && mValueIterList.pos(mLevel) < mChildIterList.pos(mLevel))
921   Если (mLevel == 0)
922     Операция — ostr << " " << this->getCoord()
923   Иначе
924     Операция — ostr << " " << this->getBoundingBox()
927 Возвращает ostr.str()
```

<a id="sym-1876868"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::NodeIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 949 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::NodeIteratorBase()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876892)

<a id="sym-1876869"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::NodeIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 950 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::NodeIteratorBase(TreeT &)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876893)

<a id="sym-1876870"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::NodeIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 952 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::NodeIteratorBase(const NodeIteratorBase & other)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876894)

<a id="sym-1876871"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 953 · prototype

```
NodeIteratorBase & openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::operator =(const NodeIteratorBase & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1876872"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::setMinDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 956 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::setMinDepth(Index minDepth)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876896)

Комментарий исходника

```
Specify the depth of the highest level of the tree to which to ascend (depth 0 = root).
```

<a id="sym-1876873"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getMinDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 958 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getMinDepth() const
```

AST · строки 958–958

```
958 Возвращает ROOT_LEVEL - Index(mMaxLevel)
```

<a id="sym-1876874"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::setMaxDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 960 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::setMaxDepth(Index maxDepth)
```

[Разбор связанной реализации](symbols-1877.md#sym-1876897)

Комментарий исходника

```
Specify the depth of the lowest level of the tree to which to descend (depth 0 = root).
```

<a id="sym-1876875"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getMaxDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 962 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getMaxDepth() const
```

AST · строки 962–962

```
962 Возвращает ROOT_LEVEL - Index(mMinLevel)
```

<a id="sym-1876876"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 966 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::test() const
```

Возвращает результат применения оператора ! к mDone.

AST · строки 966–966

```
966 Возвращает !mDone
```

<a id="sym-1876877"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 967 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::operator bool() const
```

Возвращает результат this->test без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 967–967

```
967 Возвращает this->test()
```

<a id="sym-1876878"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 972 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::next()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876898)

Комментарий исходника

```
@brief Advance to the next tile or voxel value.
@return @c true if this iterator is not yet exhausted.
```

<a id="sym-1876879"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 974 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::increment()
```

Передаёт управление this->next без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 974–974

```
974 Вызывает this->next()
```

<a id="sym-1876880"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 975 · function

```
NodeIteratorBase & openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::operator ++()
```

Границы Ctags · строки 975–975

```
975 Вызывает this->increment()
975 Возвращает *this
```

<a id="sym-1876881"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 977 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::increment(Index n)
```

AST · строки 977–977

```
977 Цикл — for (Index i = 0; i < n && this->next(); ++i)
```

<a id="sym-1876882"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 981 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getLevel() const
```

AST · строки 981–981

```
981 Возвращает mLevel
```

<a id="sym-1876883"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 984 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getDepth() const
```

AST · строки 984–984

```
984 Возвращает ROOT_LEVEL - mLevel
```

<a id="sym-1876884"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getLeafDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 985 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getLeafDepth()
```

AST · строки 985–985

```
985 Возвращает LEAF_DEPTH
```

<a id="sym-1876885"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 989 · prototype

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getCoord() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876899)

Комментарий исходника

```
@brief Return the global coordinates of the voxel or tile to which
this iterator is currently pointing.
```

<a id="sym-1876886"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 993 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getBoundingBox(CoordBBox & bbox) const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876900)

Комментарий исходника

```
@brief Return in @a bbox the axis-aligned bounding box of
the voxel or tile to which this iterator is currently pointing.
@return false if the bounding box is empty.
```

<a id="sym-1876887"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 996 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getBoundingBox() const
```

AST · строки 996–996

```
996 Объявляет — CoordBBox b;
996 Вызывает this->getBoundingBox(b)
996 Возвращает b
```

<a id="sym-1876888"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1003 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getNode(NodeT * & node) const
```

AST · строки 1003–1003

```
1003 Записывает в node значение nullptr
1003 Вызывает mIterList.getNode(mLevel, node)
```

<a id="sym-1876889"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1005 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getNode(const NodeT * & node) const
```

AST · строки 1005–1005

```
1005 Записывает в node значение nullptr
1005 Вызывает mIterList.getNode(mLevel, node)
```

<a id="sym-1876890"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1008 · function

```
TreeT * openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getTree() const
```

AST · строки 1008–1008

```
1008 Возвращает mTree
```

<a id="sym-1876891"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::summary

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1010 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::summary() const
```

[Разбор связанной реализации](symbols-1877.md#sym-1876901)

<a id="sym-1876892"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::NodeIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1025 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::NodeIteratorBase()
```

AST · строки 1025–1033

```
1025 Инициализирует — : mIterList(nullptr), mLevel(ROOT_LEVEL), mMinLevel(int(LEAF_LEVEL)), mMaxLevel(int(ROOT_LEVEL)), mDone(true), mTree(nullptr)
1032 Пустое тело функции.
```

<a id="sym-1876893"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::NodeIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1038 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::NodeIteratorBase(TreeT & tree)
```

AST · строки 1038–1047

```
1038 Инициализирует — : mIterList(nullptr), mLevel(ROOT_LEVEL), mMinLevel(int(LEAF_LEVEL)), mMaxLevel(int(ROOT_LEVEL)), mDone(false), mTree(&tree)
1046 Вызывает mIterList.setIter(RootIterTraits::begin(tree.root()))
```

<a id="sym-1876894"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::NodeIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1052 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::NodeIteratorBase(const NodeIteratorBase & other)
```

AST · строки 1052–1061

```
1052 Инициализирует — : mIterList(other.mIterList), mLevel(other.mLevel), mMinLevel(other.mMinLevel), mMaxLevel(other.mMaxLevel), mDone(other.mDone), mTree(other.mTree)
1060 Вызывает mIterList.updateBackPointers()
```

<a id="sym-1876895"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1066 · function

```
NodeIteratorBase<TreeT,RootChildOnIterT> & openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::operator =(const NodeIteratorBase & other)
```

AST · строки 1066–1078

```
1068 Если (&other != this)
1069   Записывает в mLevel значение other.mLevel
1070   Записывает в mMinLevel значение other.mMinLevel
1071   Записывает в mMaxLevel значение other.mMaxLevel
1072   Записывает в mDone значение other.mDone
1073   Записывает в mTree значение other.mTree
1074   Записывает в mIterList значение other.mIterList
1075   Вызывает mIterList.updateBackPointers()
1077 Возвращает *this
```

<a id="sym-1876896"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::setMinDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1083 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::setMinDepth(Index minDepth)
```

AST · строки 1083–1087

```
1085 Записывает в mMaxLevel значение int(ROOT_LEVEL - minDepth)
1086 Если (int(mLevel) > mMaxLevel)
1086   Вызывает this->next()
```

<a id="sym-1876897"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::setMaxDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1092 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::setMaxDepth(Index maxDepth)
```

AST · строки 1092–1097

```
1095 Записывает в mMinLevel значение int(ROOT_LEVEL - std::min(maxDepth, this->getLeafDepth()))
1096 Если (int(mLevel) < mMinLevel)
1096   Вызывает this->next()
```

<a id="sym-1876898"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1102 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::next()
```

AST · строки 1102–1129

```
1104 Тело цикла — do
1105   Если (mDone)
1105     Возвращает false
1109   Если (int(mLevel) > mMinLevel && mIterList.test(mLevel))
1110     Если (!mIterList.down(mLevel))
1110       Возвращает false
1111     Операция — --mLevel
1112   Иначе
1114     Цикл с условием — while (!mIterList.test(mLevel))
1115       Если (mLevel == ROOT_LEVEL)
1117         Записывает в mDone значение true
1118         Возвращает false
1120       Операция — ++mLevel
1121       Вызывает mIterList.next(mLevel)
1124     Если (!mIterList.down(mLevel))
1124       Возвращает false
1125     Операция — --mLevel
1104 Условие продолжения — (int(mLevel) < mMinLevel || int(mLevel) > mMaxLevel)
1128 Возвращает true
```

<a id="sym-1876899"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1134 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getCoord() const
```

AST · строки 1134–1140

```
1136 Если (mLevel != ROOT_LEVEL)
1136   Возвращает mIterList.getCoord(mLevel + 1)
1137 Объявляет — RootNodeT* root = nullptr;
1138 Вызывает this->getNode(root)
1139 Возвращает root ? root->getMinIndex() : Coord::min()
```

<a id="sym-1876900"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1145 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::getBoundingBox(CoordBBox & bbox) const
```

AST · строки 1145–1160

```
1147 Если (mLevel == ROOT_LEVEL)
1148   Объявляет — RootNodeT* root = nullptr;
1149   Вызывает this->getNode(root)
1150   Если (root == nullptr)
1151     Записывает в bbox значение CoordBBox()
1152     Возвращает false
1154   Вызывает root->getIndexRange(bbox)
1155   Возвращает true
1157 Записывает в bbox.min() значение mIterList.getCoord(mLevel + 1)
1158 Записывает в bbox.max() значение bbox.min().offsetBy(mIterList.getChildDim(mLevel + 1) - 1)
1159 Возвращает true
```

<a id="sym-1876901"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::summary

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1165 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tree::NodeIteratorBase::summary() const
```

AST · строки 1165–1179

```
1167 Объявляет — std::ostringstream ostr;
1168 Цикл — for (int lvl = int(ROOT_LEVEL); lvl >= 0 && lvl >= int(mLevel); --lvl)
1169   Если (lvl == 0)
1169     Операция — ostr << "leaf"
1170   Иначе
1170     Если (lvl == int(ROOT_LEVEL))
1170       Операция — ostr << "root"
1171     Иначе
1171       Операция — ostr << "int" << (ROOT_LEVEL - lvl)
1172   Операция — ostr << " c" << mIterList.pos(lvl)
1173   Если (lvl > int(mLevel))
1173     Операция — ostr << " / "
1175 Объявляет — CoordBBox bbox;
1176 Вызывает this->getBoundingBox(bbox)
1177 Операция — ostr << " " << bbox
1178 Возвращает ostr.str()
```

<a id="sym-1876902"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::LeafIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1201 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::LeafIteratorBase()
```

AST · строки 1201–1201

```
1201 Инициализирует — : mIterList(nullptr), mTree(nullptr)
1201 Пустое тело функции.
```

<a id="sym-1876903"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::LeafIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1203 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::LeafIteratorBase(TreeT & tree)
```

AST · строки 1203–1212

```
1203 Инициализирует — : mIterList(nullptr), mTree(&tree)
1206 Вызывает mIterList.setIter(RootIterTraits::begin(tree.root()))
1208 Объявляет — Index lvl = ROOT_LEVEL;
1209 Цикл — for ( ; lvl > 0 && mIterList.down(lvl); --lvl)
1211 Если (lvl > 0)
1211   Вызывает this->next()
```

<a id="sym-1876904"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::LeafIteratorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1214 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::LeafIteratorBase(const LeafIteratorBase & other)
```

AST · строки 1214–1217

```
1214 Инициализирует — : mIterList(other.mIterList), mTree(other.mTree)
1216 Вызывает mIterList.updateBackPointers()
```

<a id="sym-1876905"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1218 · function

```
LeafIteratorBase & openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::operator =(const LeafIteratorBase & other)
```

Границы Ctags · строки 1218–1226

```
1220 Если (&other != this)
1221   Записывает в mTree значение other.mTree
1222   Записывает в mIterList значение other.mIterList
1223   Вызывает mIterList.updateBackPointers()
1225 Возвращает *this
```

<a id="sym-1876906"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::getLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1230 · function

```
LeafNodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::getLeaf() const
```

AST · строки 1230–1235

```
1232 Объявляет — LeafNodeT* n = nullptr;
1233 Вызывает mIterList.getNode(LEAF_LEVEL, n)
1234 Возвращает n
```

<a id="sym-1876907"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1236 · function

```
LeafNodeT & openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::operator *() const
```

Границы Ctags · строки 1236–1236

```
1236 Возвращает *this->getLeaf()
```

<a id="sym-1876908"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::operator ->

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1237 · function

```
LeafNodeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::operator ->() const
```

Возвращает результат this->getLeaf без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1237–1237

```
1237 Возвращает this->getLeaf()
```

<a id="sym-1876909"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1240 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::test() const
```

Возвращает результат mIterList.test с аргументами LEAF_PARENT_LEVEL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1240–1240

```
1240 Возвращает mIterList.test(LEAF_PARENT_LEVEL)
```

<a id="sym-1876910"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1241 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::operator bool() const
```

Возвращает результат this->test без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1241–1241

```
1241 Возвращает this->test()
```

<a id="sym-1876911"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1245 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::next()
```

[Разбор связанной реализации](symbols-1877.md#sym-1876916)

Комментарий исходника

```
@{
Advance the iterator to the next leaf node.
```

<a id="sym-1876912"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1246 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::increment()
```

Передаёт управление this->next без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1246–1246

```
1246 Вызывает this->next()
```

<a id="sym-1876913"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1247 · function

```
LeafIteratorBase & openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::operator ++()
```

Границы Ctags · строки 1247–1247

```
1247 Вызывает this->increment()
1247 Возвращает *this
```

<a id="sym-1876914"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1250 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::increment(Index n)
```

AST · строки 1250–1250

```
1250 Цикл — for (Index i = 0; i < n && this->next(); ++i)
```

<a id="sym-1876915"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::getTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1252 · function

```
TreeT * openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::getTree() const
```

AST · строки 1252–1252

```
1252 Возвращает mTree
```

<a id="sym-1876916"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1267 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::LeafIteratorBase::next()
```

AST · строки 1267–1294

```
1271 Если (mIterList.test(LEAF_PARENT_LEVEL) && mIterList.next(LEAF_PARENT_LEVEL))
1272   Вызывает mIterList.down(LEAF_PARENT_LEVEL)
1273   Возвращает true
1276 Объявляет — Index lvl = LEAF_PARENT_LEVEL;
1277 Цикл с условием — while (!mIterList.test(LEAF_PARENT_LEVEL))
1278   Если (mIterList.test(lvl))
1279     Вызывает mIterList.next(lvl)
1280   Иначе
1281     Тело цикла — do
1284       Если (lvl == ROOT_LEVEL)
1284         Возвращает false
1285       Операция — ++lvl
1286       Если (mIterList.test(lvl))
1286         Вызывает mIterList.next(lvl)
1281     Условие продолжения — (!mIterList.test(lvl))
1290   Цикл с условием — while (lvl > LEAF_PARENT_LEVEL && mIterList.down(lvl))
1290     Операция — --lvl
1292 Вызывает mIterList.down(LEAF_PARENT_LEVEL)
1293 Возвращает true
```

<a id="sym-1876917"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::IteratorRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1309 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::IteratorRange(const IterT & iter,size_t grainSize=8)
```

AST · строки 1309–1315

```
1309 Инициализирует — : mIter(iter), mGrainSize(grainSize), mSize(0)
1314 Записывает в mSize значение this->size()
```

<a id="sym-1876918"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::IteratorRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1320 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::IteratorRange(IteratorRange & other,tbb::split)
```

AST · строки 1320–1326

```
1320 Инициализирует — : mIter(other.mIter), mGrainSize(other.mGrainSize), mSize(other.mSize >> 1)
1325 Вызывает other.increment(mSize)
```

<a id="sym-1876919"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::iterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1331 · function

```
const IterT & openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::iterator() const
```

Границы Ctags · строки 1331–1331

```
1331 Возвращает mIter
```

<a id="sym-1876920"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1333 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::empty() const
```

AST · строки 1333–1333

```
1333 Возвращает mSize == 0 || !mIter.test()
```

<a id="sym-1876921"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1334 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::test() const
```

AST · строки 1334–1334

```
1334 Возвращает !this->empty()
```

<a id="sym-1876922"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1335 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::operator bool() const
```

Границы Ctags · строки 1335–1335

```
1335 Возвращает !this->empty()
```

<a id="sym-1876923"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::is_divisible

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1339 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::is_divisible() const
```

Результат определяет оператор > для левого операнда mSize и правого операнда mGrainSize.

AST · строки 1339–1339

```
1339 Возвращает mSize > mGrainSize
```

<a id="sym-1876924"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1342 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::increment(size_t n=1)
```

AST · строки 1342–1342

```
1342 Цикл — for ( ; n > 0 && mSize > 0; --n, --mSize, ++mIter)
```

<a id="sym-1876925"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1344 · function

```
IteratorRange & openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::operator ++()
```

Границы Ctags · строки 1344–1344

```
1344 Вызывает this->increment()
1344 Возвращает *this
```

<a id="sym-1876926"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1347 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::next()
```

AST · строки 1347–1347

```
1347 Вызывает this->increment()
1347 Возвращает this->test()
```

<a id="sym-1876927"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/TreeIterator.h, строка 1350 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tree::IteratorRange::size() const
```

AST · строки 1350–1350

```
1350 Объявляет — size_t n = 0;
1350 Цикл — for (IterT it(mIter); it.test(); ++n, ++it)
1350 Возвращает n
```

<a id="sym-1876928"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::isSafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 163 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::isSafe()
```

AST · строки 163–163

```
163 Возвращает IsSafe
```

<a id="sym-1876929"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::ValueAccessorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 168 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::ValueAccessorBase(TreeType & tree)
```

AST · строки 168–172

```
169 Инициализирует — : mTree(&tree)
171 Если (IsSafe)
171   Вызывает tree.attachAccessor(*this)
```

<a id="sym-1876930"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::~ValueAccessorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 174 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::~ValueAccessorBase()
```

AST · строки 174–174

```
174 Если (IsSafe && mTree)
174   Вызывает mTree->releaseAccessor(*this)
```

<a id="sym-1876931"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::ValueAccessorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 178 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::ValueAccessorBase(const ValueAccessorBase & other)
```

AST · строки 178–182

```
179 Инициализирует — : mTree(other.mTree)
181 Если (IsSafe && mTree)
181   Вызывает mTree->attachAccessor(*this)
```

<a id="sym-1876932"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 184 · function

```
ValueAccessorBase & openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::operator =(const ValueAccessorBase & other)
```

Границы Ctags · строки 184–192

```
186 Если (&other != this)
187   Если (IsSafe && mTree)
187     Вызывает mTree->releaseAccessor(*this)
188   Записывает в mTree значение other.mTree
189   Если (IsSafe && mTree)
189     Вызывает mTree->attachAccessor(*this)
191 Возвращает *this
```

<a id="sym-1876933"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::getTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 198 · function

```
TreeType * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::getTree() const
```

AST · строки 198–198

```
198 Возвращает mTree
```

<a id="sym-1876934"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 201 · function

```
TreeType & openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::tree() const
```

Границы Ctags · строки 201–201

```
201 Вызывает OPENVDB_ASSERT(mTree)
201 Возвращает *mTree
```

<a id="sym-1876935"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 204 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::clear()
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1876936"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::release

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 209 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorBase::release()
```

Выполняет присваивание mTree из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–209

```
209 Записывает в mTree значение nullptr
```

<a id="sym-1876937"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLock::lock

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 313 · function

```
auto openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLock::lock() const
```

Возвращает результат std::scoped_lock с аргументами m. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–313

```
313 Возвращает std::scoped_lock(m)
```

<a id="sym-1876938"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLock::lock

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 322 · function

```
auto openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLock::lock() const
```

AST · строки 322–322

```
322 Возвращает 0
```

<a id="sym-1876939"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLeafBuffer::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 337 · function

```
const typename TreeTypeT::ValueType * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLeafBuffer::buffer()
```

AST · строки 337–337

```
337 Вызывает OPENVDB_ASSERT(mBuffer)
337 Возвращает mBuffer
```

<a id="sym-1876940"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLeafBuffer::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 338 · function

```
const typename TreeTypeT::ValueType * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLeafBuffer::buffer() const
```

AST · строки 338–338

```
338 Вызывает OPENVDB_ASSERT(mBuffer)
338 Возвращает mBuffer
```

<a id="sym-1876941"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLeafBuffer::setBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 339 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLeafBuffer::setBuffer(const typename TreeTypeT::ValueType * b) const
```

Выполняет присваивание mBuffer из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–339

```
339 Записывает в mBuffer значение b
```

<a id="sym-1876942"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLeafBuffer::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 353 · function

```
TreeTypeT::ValueType * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLeafBuffer::buffer()
```

AST · строки 353–353

```
353 Вызывает OPENVDB_ASSERT(false)
353 Возвращает nullptr
```

<a id="sym-1876943"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLeafBuffer::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 354 · function

```
TreeTypeT::ValueType * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLeafBuffer::buffer() const
```

AST · строки 354–354

```
354 Вызывает OPENVDB_ASSERT(false)
354 Возвращает nullptr
```

<a id="sym-1876944"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLeafBuffer::setBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 355 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorLeafBuffer::setBuffer(const typename TreeTypeT::ValueType *) const
```

Передаёт управление OPENVDB_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 355–355

```
355 Вызывает OPENVDB_ASSERT(false)
```

<a id="sym-1876945"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::ValueAccessorImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 425 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::ValueAccessorImpl(TreeType & tree)
```

AST · строки 425–432

```
426 Инициализирует — : BaseT(tree) , LeafCacheT() , LockT() , mKeys() , mNodes()
431 Вызывает this->clear()
```

<a id="sym-1876946"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::~ValueAccessorImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 434 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::~ValueAccessorImpl()
```

Явное объявление · строки 434–434

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1876947"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::ValueAccessorImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 435 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::ValueAccessorImpl(const ValueAccessorImpl &)
```

Явное объявление · строки 435–435

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1876948"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 436 · prototype

```
ValueAccessorImpl & openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::operator =(const ValueAccessorImpl &)
```

Явное объявление · строки 436–436

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1876949"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::isCached

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 441 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::isCached(const Coord & xyz) const
```

AST · строки 441–451

```
443 Возвращает this->evalFirstIndex([&](const auto Idx) -> bool { using NodeType = typename NodeLevelList::template Get<Idx>; // @warning Putting this exp in the if statement crashes GCC9 constexpr bool IsRoot = std::is_same<RootNodeT, NodeType>::value; if constexpr(IsRoot) return false; else return (this->isHashed<NodeType>(xyz)); })
```

<a id="sym-1876950"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::isCached::__anone20690770102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 444 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::isCached::__anone20690770102(const auto Idx)
```

Лямбда AST · строки 444–450

```
443 Захват лямбды — [&]
445 Операция — using NodeType = typename NodeLevelList::template Get<Idx>;
447 Объявляет — constexpr bool IsRoot = std::is_same<RootNodeT, NodeType>::value;
448 Если (IsRoot)
448   Возвращает false
449 Иначе
449   Возвращает (this->isHashed<NodeType>(xyz))
```

<a id="sym-1876951"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 455 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::getValue(const Coord & xyz) const
```

Границы Ctags · строки 455–476

```
459 Возвращает *this->evalFirstIndex([&](const auto Idx) -> const ValueType* { using NodeType = typename NodeLevelList::template Get<Idx>; // If not cached return a nullptr. Note that this operator is // guaranteed to return a value as the last node in the chain // is a RootNode and isHashed always returns true for this case if (!this->isHashed<NodeType>(xyz)) return nullptr; if constexpr(IsLeafAndBypassLeafAPI<NodeType>) { return &(LeafCacheT::buffer()[LeafNodeT::coordToOffset(xyz)]); } else { auto node = mNodes.template get<Idx>(); OPENVDB_ASSERT(node); return &(node->getValueAndCache(xyz, *this)); } })
```

<a id="sym-1876952"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::getValue::__anone20690770202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 460 · function

```
const ValueType * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::getValue::__anone20690770202(const auto Idx)
```

Лямбда AST · строки 460–475

```
459 Захват лямбды — [&]
461 Операция — using NodeType = typename NodeLevelList::template Get<Idx>;
465 Если (!this->isHashed<NodeType>(xyz))
465   Возвращает nullptr
467 Если (IsLeafAndBypassLeafAPI<NodeType>)
468   Возвращает &(LeafCacheT::buffer()[LeafNodeT::coordToOffset(xyz)])
470 Иначе
471   Объявляет — auto node = mNodes.template get<Idx>();
472   Вызывает OPENVDB_ASSERT(node)
473   Возвращает &(node->getValueAndCache(xyz, *this))
```

<a id="sym-1876953"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 480 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::isValueOn(const Coord & xyz) const
```

AST · строки 480–486

```
482 Возвращает this->evalFirstCached(xyz, [&](const auto node) -> bool { OPENVDB_ASSERT(node); return node->isValueOnAndCache(xyz, *this); })
```

<a id="sym-1876954"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::isValueOn::__anone20690770302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 482 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::isValueOn::__anone20690770302(const auto node)
```

Лямбда AST · строки 482–485

```
482 Захват лямбды — [&]
483 Вызывает OPENVDB_ASSERT(node)
484 Возвращает node->isValueOnAndCache(xyz, *this)
```

<a id="sym-1876955"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 492 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeValue(const Coord & xyz,ValueType & value) const
```

AST · строки 492–508

```
494 Возвращает this->evalFirstCached(xyz, [&](const auto node) -> bool { using NodeType = std::remove_pointer_t<decltype(node)>; OPENVDB_ASSERT(node); if constexpr(IsLeafAndBypassLeafAPI<NodeType>) { const auto offset = LeafNodeT::coordToOffset(xyz); value = LeafCacheT::buffer()[offset]; return node->isValueOn(offset); } else { return node->probeValueAndCache(xyz, value, *this); } })
```

<a id="sym-1876956"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeValue::__anone20690770402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 495 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeValue::__anone20690770402(const auto node)
```

Лямбда AST · строки 495–507

```
494 Захват лямбды — [&]
496 Операция — using NodeType = std::remove_pointer_t<decltype(node)>;
497 Вызывает OPENVDB_ASSERT(node)
499 Если (IsLeafAndBypassLeafAPI<NodeType>)
500   Объявляет — const auto offset = LeafNodeT::coordToOffset(xyz);
501   Записывает в value значение LeafCacheT::buffer()[offset]
502   Возвращает node->isValueOn(offset)
504 Иначе
505   Возвращает node->probeValueAndCache(xyz, value, *this)
```

<a id="sym-1876957"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::getValueDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 516 · function

```
int openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::getValueDepth(const Coord & xyz) const
```

AST · строки 516–530

```
518 Возвращает this->evalFirstCached(xyz, [&](const auto node) -> int { using NodeType = std::remove_pointer_t<decltype(node)>; OPENVDB_ASSERT(node); if constexpr(std::is_same<RootNodeT, NodeType>::value) { return node->getValueDepthAndCache(xyz, *this); } else { return int(RootNodeT::LEVEL - node->getValueLevelAndCache(xyz, *this)); } })
```

<a id="sym-1876958"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::getValueDepth::__anone20690770502

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 519 · function

```
int openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::getValueDepth::__anone20690770502(const auto node)
```

Лямбда AST · строки 519–529

```
518 Захват лямбды — [&]
520 Операция — using NodeType = std::remove_pointer_t<decltype(node)>;
521 Вызывает OPENVDB_ASSERT(node)
523 Если (std::is_same<RootNodeT, NodeType>::value)
524   Возвращает node->getValueDepthAndCache(xyz, *this)
526 Иначе
527   Возвращает int(RootNodeT::LEVEL - node->getValueLevelAndCache(xyz, *this))
```

<a id="sym-1876959"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::isVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 535 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::isVoxel(const Coord & xyz) const
```

AST · строки 535–540

```
537 Вызывает OPENVDB_ASSERT(BaseT::mTree)
538 Возвращает this->getValueDepth(xyz) == static_cast<int>(RootNodeT::LEVEL)
```

<a id="sym-1876960"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 550 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValue(const Coord & xyz,const ValueType & value)
```

AST · строки 550–567

```
552 Операция — static_assert(!BaseT::IsConstTree, "can't modify a const tree's values");
553 Вызывает this->evalFirstCached(xyz, [&](const auto node) -> void { using NodeType = std::remove_pointer_t<decltype(node)>; OPENVDB_ASSERT(node); if constexpr(IsLeafAndBypassLeafAPI<NodeType>) { const auto offset = LeafNodeT::coordToOffset(xyz); const_cast<ValueType&>(LeafCacheT::buffer()[offset]) = value; const_cast<NodeType*>(node)->setValueOn(offset); } else { const_cast<NodeType*>(node)->setValueAndCache(xyz, value, *this); } })
```

<a id="sym-1876961"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValue::__anone20690770602

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 554 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValue::__anone20690770602(const auto node)
```

Лямбда AST · строки 554–566

```
553 Захват лямбды — [&]
555 Операция — using NodeType = std::remove_pointer_t<decltype(node)>;
556 Вызывает OPENVDB_ASSERT(node)
558 Если (IsLeafAndBypassLeafAPI<NodeType>)
559   Объявляет — const auto offset = LeafNodeT::coordToOffset(xyz);
560   Записывает в const_cast<ValueType&>(LeafCacheT::buffer()[offset]) значение value
561   Вызывает const_cast<NodeType*>(node)->setValueOn(offset)
563 Иначе
564   Вызывает const_cast<NodeType*>(node)->setValueAndCache(xyz, value, *this)
```

<a id="sym-1876962"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 569 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValueOn(const Coord & xyz,const ValueType & value)
```

Передаёт управление this->setValue с аргументами xyz, value. Сам вызов записан как отдельная инструкция.

AST · строки 569–569

```
569 Вызывает this->setValue(xyz, value)
```

<a id="sym-1876963"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 578 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValueOnly(const Coord & xyz,const ValueType & value)
```

AST · строки 578–598

```
580 Операция — static_assert(!BaseT::IsConstTree, "can't modify a const tree's values");
583 Вызывает this->evalFirstIndex([&](const auto Idx) -> bool { using NodeType = typename NodeLevelList::template Get<Idx>; if (!this->isHashed<NodeType>(xyz)) return false; if constexpr(IsLeafAndBypassLeafAPI<NodeType>) { const_cast<ValueType&>(LeafCacheT::buffer()[LeafNodeT::coordToOffset(xyz)]) = value; } else { auto node = mNodes.template get<Idx>(); OPENVDB_ASSERT(node); const_cast<NodeType*>(node)->setValueOnlyAndCache(xyz, value, *this); } return true; })
```

<a id="sym-1876964"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValueOnly::__anone20690770702

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 584 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValueOnly::__anone20690770702(const auto Idx)
```

Лямбда AST · строки 584–597

```
583 Захват лямбды — [&]
585 Операция — using NodeType = typename NodeLevelList::template Get<Idx>;
586 Если (!this->isHashed<NodeType>(xyz))
586   Возвращает false
588 Если (IsLeafAndBypassLeafAPI<NodeType>)
589   Записывает в const_cast<ValueType&>(LeafCacheT::buffer()[LeafNodeT::coordToOffset(xyz)]) значение value
591 Иначе
592   Объявляет — auto node = mNodes.template get<Idx>();
593   Вызывает OPENVDB_ASSERT(node)
594   Вызывает const_cast<NodeType*>(node)->setValueOnlyAndCache(xyz, value, *this)
596 Возвращает true
```

<a id="sym-1876965"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 607 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValueOff(const Coord & xyz,const ValueType & value)
```

AST · строки 607–624

```
609 Операция — static_assert(!BaseT::IsConstTree, "can't modify a const tree's values");
610 Вызывает this->evalFirstCached(xyz, [&](const auto node) -> void { using NodeType = std::remove_pointer_t<decltype(node)>; OPENVDB_ASSERT(node); if constexpr(IsLeafAndBypassLeafAPI<NodeType>) { const auto offset = LeafNodeT::coordToOffset(xyz); const_cast<ValueType&>(LeafCacheT::buffer()[offset]) = value; const_cast<NodeType*>(node)->setValueOff(offset); } else { const_cast<NodeType*>(node)->setValueOffAndCache(xyz, value, *this); } })
```

<a id="sym-1876966"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValueOff::__anone20690770802

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 611 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValueOff::__anone20690770802(const auto node)
```

Лямбда AST · строки 611–623

```
610 Захват лямбды — [&]
612 Операция — using NodeType = std::remove_pointer_t<decltype(node)>;
613 Вызывает OPENVDB_ASSERT(node)
615 Если (IsLeafAndBypassLeafAPI<NodeType>)
616   Объявляет — const auto offset = LeafNodeT::coordToOffset(xyz);
617   Записывает в const_cast<ValueType&>(LeafCacheT::buffer()[offset]) значение value
618   Вызывает const_cast<NodeType*>(node)->setValueOff(offset)
620 Иначе
621   Вызывает const_cast<NodeType*>(node)->setValueOffAndCache(xyz, value, *this)
```

<a id="sym-1876967"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 632 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::modifyValue(const Coord & xyz,const ModifyOp & op)
```

AST · строки 632–649

```
634 Операция — static_assert(!BaseT::IsConstTree, "can't modify a const tree's values");
635 Вызывает this->evalFirstCached(xyz, [&](const auto node) -> void { using NodeType = std::remove_pointer_t<decltype(node)>; OPENVDB_ASSERT(node); if constexpr(IsLeafAndBypassLeafAPI<NodeType>) { const auto offset = LeafNodeT::coordToOffset(xyz); op(const_cast<ValueType&>(LeafCacheT::buffer()[offset])); const_cast<NodeType*>(node)->setActiveState(offset, true); } else { const_cast<NodeType*>(node)->modifyValueAndCache(xyz, op, *this); } })
```

<a id="sym-1876968"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::modifyValue::__anone20690770902

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 636 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::modifyValue::__anone20690770902(const auto node)
```

Лямбда AST · строки 636–648

```
635 Захват лямбды — [&]
637 Операция — using NodeType = std::remove_pointer_t<decltype(node)>;
638 Вызывает OPENVDB_ASSERT(node)
640 Если (IsLeafAndBypassLeafAPI<NodeType>)
641   Объявляет — const auto offset = LeafNodeT::coordToOffset(xyz);
642   Вызывает op(const_cast<ValueType&>(LeafCacheT::buffer()[offset]))
643   Вызывает const_cast<NodeType*>(node)->setActiveState(offset, true)
645 Иначе
646   Вызывает const_cast<NodeType*>(node)->modifyValueAndCache(xyz, op, *this)
```

<a id="sym-1876969"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::modifyValueAndActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 656 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::modifyValueAndActiveState(const Coord & xyz,const ModifyOp & op)
```

AST · строки 656–674

```
658 Операция — static_assert(!BaseT::IsConstTree, "can't modify a const tree's values");
659 Вызывает this->evalFirstCached(xyz, [&](const auto node) -> void { using NodeType = std::remove_pointer_t<decltype(node)>; OPENVDB_ASSERT(node); if constexpr(IsLeafAndBypassLeafAPI<NodeType>) { const auto offset = LeafNodeT::coordToOffset(xyz); bool state = node->isValueOn(offset); op(const_cast<ValueType&>(LeafCacheT::buffer()[offset]), state); const_cast<NodeType*>(node)->setActiveState(offset, state); } else { const_cast<NodeType*>(node)->modifyValueAndActiveStateAndCache(xyz, op, *this); } })
```

<a id="sym-1876970"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::modifyValueAndActiveState::__anone20690770a02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 660 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::modifyValueAndActiveState::__anone20690770a02(const auto node)
```

Лямбда AST · строки 660–673

```
659 Захват лямбды — [&]
661 Операция — using NodeType = std::remove_pointer_t<decltype(node)>;
662 Вызывает OPENVDB_ASSERT(node)
664 Если (IsLeafAndBypassLeafAPI<NodeType>)
665   Объявляет — const auto offset = LeafNodeT::coordToOffset(xyz);
666   Объявляет — bool state = node->isValueOn(offset);
667   Вызывает op(const_cast<ValueType&>(LeafCacheT::buffer()[offset]), state)
668   Вызывает const_cast<NodeType*>(node)->setActiveState(offset, state)
670 Иначе
671   Вызывает const_cast<NodeType*>(node)->modifyValueAndActiveStateAndCache(xyz, op, *this)
```

<a id="sym-1876971"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 683 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setActiveState(const Coord & xyz,bool on=true)
```

AST · строки 683–692

```
685 Операция — static_assert(!BaseT::IsConstTree, "can't modify a const tree's values");
686 Вызывает this->evalFirstCached(xyz, [&](const auto node) -> void { using NodeType = std::remove_pointer_t<decltype(node)>; OPENVDB_ASSERT(node); const_cast<NodeType*>(node)->setActiveStateAndCache(xyz, on, *this); })
```

<a id="sym-1876972"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setActiveState::__anone20690770b02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 687 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setActiveState::__anone20690770b02(const auto node)
```

Лямбда AST · строки 687–691

```
686 Захват лямбды — [&]
688 Операция — using NodeType = std::remove_pointer_t<decltype(node)>;
689 Вызывает OPENVDB_ASSERT(node)
690 Вызывает const_cast<NodeType*>(node)->setActiveStateAndCache(xyz, on, *this)
```

<a id="sym-1876973"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 698 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValueOn(const Coord & xyz)
```

Передаёт управление this->setActiveState с аргументами xyz, true. Сам вызов записан как отдельная инструкция.

AST · строки 698–698

```
698 Вызывает this->setActiveState(xyz, true)
```

<a id="sym-1876974"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 704 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::setValueOff(const Coord & xyz)
```

Передаёт управление this->setActiveState с аргументами xyz, false. Сам вызов записан как отдельная инструкция.

AST · строки 704–704

```
704 Вызывает this->setActiveState(xyz, false)
```

<a id="sym-1876975"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::touchLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 715 · function

```
LeafNodeT * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::touchLeaf(const Coord & xyz)
```

AST · строки 715–724

```
717 Операция — static_assert(!BaseT::IsConstTree, "can't get a non-const node from a const tree");
718 Возвращает this->evalFirstCached(xyz, [&](const auto node) -> LeafNodeT* { using NodeType = std::remove_pointer_t<decltype(node)>; OPENVDB_ASSERT(node); return const_cast<NodeType*>(node)->touchLeafAndCache(xyz, *this); })
```

<a id="sym-1876976"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::touchLeaf::__anone20690770c02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 719 · function

```
LeafNodeT * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::touchLeaf::__anone20690770c02(const auto node)
```

Лямбда AST · строки 719–723

```
718 Захват лямбды — [&]
720 Операция — using NodeType = std::remove_pointer_t<decltype(node)>;
721 Вызывает OPENVDB_ASSERT(node)
722 Возвращает const_cast<NodeType*>(node)->touchLeafAndCache(xyz, *this)
```

<a id="sym-1876977"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::addLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 729 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::addLeaf(LeafNodeT * leaf)
```

AST · строки 729–741

```
731 Объявляет — constexpr int64_t Start = NodeLevelList::template Index<LeafNodeT> + 1;
732 Операция — static_assert(!BaseT::IsConstTree, "can't add a node to a const tree");
733 Операция — static_assert(Start >= 0);
734 Вызывает OPENVDB_ASSERT(leaf)
735 Вызывает this->evalFirstCached<Start>(leaf->origin(), [&](const auto node) -> void { using NodeType = std::remove_pointer_t<decltype(node)>; OPENVDB_ASSERT(node); const_cast<NodeType*>(node)->addLeafAndCache(leaf, *this); })
```

<a id="sym-1876978"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::addLeaf::__anone20690770d02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 736 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::addLeaf::__anone20690770d02(const auto node)
```

Лямбда AST · строки 736–740

```
735 Захват лямбды — [&]
737 Операция — using NodeType = std::remove_pointer_t<decltype(node)>;
738 Вызывает OPENVDB_ASSERT(node)
739 Вызывает const_cast<NodeType*>(node)->addLeafAndCache(leaf, *this)
```

<a id="sym-1876979"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 754 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::addTile(Index level,const Coord & xyz,const ValueType & value,bool state)
```

AST · строки 754–765

```
756 Объявляет — constexpr int64_t Start = NodeLevelList::template Index<LeafNodeT> + 1;
757 Операция — static_assert(!BaseT::IsConstTree, "can't add a tile to a const tree");
758 Операция — static_assert(Start >= 0);
759 Вызывает this->evalFirstCached<Start>(xyz, [&](const auto node) -> void { using NodeType = std::remove_pointer_t<decltype(node)>; OPENVDB_ASSERT(node); const_cast<NodeType*>(node)->addTileAndCache(level, xyz, value, state, *this); })
```

<a id="sym-1876980"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::addTile::__anone20690770e02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 760 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::addTile::__anone20690770e02(const auto node)
```

Лямбда AST · строки 760–764

```
759 Захват лямбды — [&]
761 Операция — using NodeType = std::remove_pointer_t<decltype(node)>;
762 Вызывает OPENVDB_ASSERT(node)
763 Вызывает const_cast<NodeType*>(node)->addTileAndCache(level, xyz, value, state, *this)
```

<a id="sym-1876981"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 777 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeNode(const Coord & xyz)
```

AST · строки 777–802

```
779 Операция — static_assert(!BaseT::IsConstTree, "can't get a non-const node from a const tree");
780 Возвращает this->evalFirstPred([&](const auto Idx) -> bool { using NodeType = typename NodeLevelList::template Get<Idx>; // @warning Putting this exp in the if statement crashes GCC9 constexpr bool NodeMayBeCached = std::is_same<NodeT, NodeType>::value || NodeT::LEVEL < NodeType::LEVEL; if constexpr(NodeMayBeCached) return this->isHashed<NodeType>(xyz); else return false; }, [&](const auto node) -> NodeT* { using NodeType = std::remove_pointer_t<decltype(node)>; OPENVDB_ASSERT(node); if constexpr(std::is_same<NodeT, NodeType>::value) { return const_cast<NodeT*>(node); } else { OPENVDB_ASSERT(NodeT::LEVEL < NodeType::LEVEL); return const_cast<NodeType*>(node)->template probeNodeAndCache<NodeT>(xyz, *this); } })
```

<a id="sym-1876982"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeNode::__anone20690770f02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 781 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeNode::__anone20690770f02(const auto Idx)
```

Лямбда AST · строки 781–789

```
780 Захват лямбды — [&]
782 Операция — using NodeType = typename NodeLevelList::template Get<Idx>;
784 Объявляет — constexpr bool NodeMayBeCached = std::is_same<NodeT, NodeType>::value || NodeT::LEVEL < NodeType::LEVEL;
787 Если (NodeMayBeCached)
787   Возвращает this->isHashed<NodeType>(xyz)
788 Иначе
788   Возвращает false
```

<a id="sym-1876983"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeNode::__anone20690771002

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 791 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeNode::__anone20690771002(const auto node)
```

Лямбда AST · строки 791–801

```
790 Захват лямбды — [&]
792 Операция — using NodeType = std::remove_pointer_t<decltype(node)>;
793 Вызывает OPENVDB_ASSERT(node)
794 Если (std::is_same<NodeT, NodeType>::value)
795   Возвращает const_cast<NodeT*>(node)
797 Иначе
798   Вызывает OPENVDB_ASSERT(NodeT::LEVEL < NodeType::LEVEL)
799   Возвращает const_cast<NodeType*>(node)->template probeNodeAndCache<NodeT>(xyz, *this)
```

<a id="sym-1876984"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeConstNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 805 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeConstNode(const Coord & xyz) const
```

AST · строки 805–829

```
807 Возвращает this->evalFirstPred([&](const auto Idx) -> bool { using NodeType = typename NodeLevelList::template Get<Idx>; // @warning Putting this exp in the if statement crashes GCC9 constexpr bool NodeMayBeCached = std::is_same<NodeT, NodeType>::value || NodeT::LEVEL < NodeType::LEVEL; if constexpr(NodeMayBeCached) return this->isHashed<NodeType>(xyz); else return false; }, [&](const auto node) -> const NodeT* { using NodeType = std::remove_pointer_t<decltype(node)>; OPENVDB_ASSERT(node); if constexpr(std::is_same<NodeT, NodeType>::value) { return node; } else { OPENVDB_ASSERT(NodeT::LEVEL < NodeType::LEVEL); return const_cast<NodeType*>(node)->template probeConstNodeAndCache<NodeT>(xyz, *this); } })
```

<a id="sym-1876985"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeConstNode::__anone20690771102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 808 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeConstNode::__anone20690771102(const auto Idx)
```

Лямбда AST · строки 808–816

```
807 Захват лямбды — [&]
809 Операция — using NodeType = typename NodeLevelList::template Get<Idx>;
811 Объявляет — constexpr bool NodeMayBeCached = std::is_same<NodeT, NodeType>::value || NodeT::LEVEL < NodeType::LEVEL;
814 Если (NodeMayBeCached)
814   Возвращает this->isHashed<NodeType>(xyz)
815 Иначе
815   Возвращает false
```

<a id="sym-1876986"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeConstNode::__anone20690771202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 818 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeConstNode::__anone20690771202(const auto node)
```

Лямбда AST · строки 818–828

```
817 Захват лямбды — [&]
819 Операция — using NodeType = std::remove_pointer_t<decltype(node)>;
820 Вызывает OPENVDB_ASSERT(node)
821 Если (std::is_same<NodeT, NodeType>::value)
822   Возвращает node
824 Иначе
825   Вызывает OPENVDB_ASSERT(NodeT::LEVEL < NodeType::LEVEL)
826   Возвращает const_cast<NodeType*>(node)->template probeConstNodeAndCache<NodeT>(xyz, *this)
```

<a id="sym-1876987"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 836 · function

```
LeafNodeT * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeLeaf(const Coord & xyz)
```

AST · строки 836–836

```
836 Возвращает this->template probeNode<LeafNodeT>(xyz)
```

<a id="sym-1876988"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 837 · function

```
const LeafNodeT * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeLeaf(const Coord & xyz) const
```

Возвращает результат this->probeConstLeaf с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–837

```
837 Возвращает this->probeConstLeaf(xyz)
```

<a id="sym-1876989"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeConstLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 838 · function

```
const LeafNodeT * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::probeConstLeaf(const Coord & xyz) const
```

AST · строки 838–841

```
840 Возвращает this->template probeConstNode<LeafNodeT>(xyz)
```

<a id="sym-1876990"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::getNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 848 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::getNode()
```

AST · строки 848–854

```
850 Операция — using NodeType = typename std::decay<NodeT>::type;
851 Объявляет — static constexpr int64_t Idx = NodeLevelList::template Index<NodeType>;
852 Если (Idx >= 0)
852   Возвращает mNodes.template get<Idx>()
853 Иначе
853   Возвращает nullptr
```

<a id="sym-1876991"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::insertNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 860 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::insertNode(const Coord & xyz,NodeT & node)
```

Передаёт управление this->insert с аргументами xyz, &node. Сам вызов записан как отдельная инструкция.

AST · строки 860–863

```
862 Вызывает this->insert(xyz, &node)
```

<a id="sym-1876992"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::eraseNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 869 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::eraseNode()
```

AST · строки 869–876

```
871 Объявляет — static constexpr int64_t Idx = NodeLevelList::template Index<NodeT>;
872 Если (Idx >= 0)
873   Записывает в mKeys[Idx] значение Coord::max()
874   Записывает в mNodes.template get<Idx>() значение nullptr
```

<a id="sym-1876993"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 880 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::clear()
```

AST · строки 880–891

```
882 Вызывает mKeys.fill(Coord::max())
883 Вызывает mNodes.foreach([](auto& node) { node = nullptr; })
884 Если (BypassLeafAPI)
885   Вызывает LeafCacheT::setBuffer(nullptr)
887 Если (BaseT::mTree)
888   Объявляет — static constexpr int64_t Idx = NodeLevelList::template Index<RootNodeT>;
889   Записывает в mNodes.template get<Idx>() значение const_cast<RootNodeT*>(&(BaseT::mTree->root()))
```

<a id="sym-1876994"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::clear::__anone20690771302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 883 · function

```
openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::clear::__anone20690771302(auto& node)
```

Лямбда AST · строки 883–883

```
883 Захват лямбды — []
883 Записывает в node значение nullptr
```

<a id="sym-1876995"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::release

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 904 · function

```
void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::release()
```

AST · строки 904–908

```
906 Вызывает this->BaseT::release()
907 Вызывает this->clear()
```

<a id="sym-1876996"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::insert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 918 · function

```
OPENVDB_FORCE_INLINE void openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::insert(const Coord & xyz,const NodeT * node) const
```

AST · строки 918–934

```
923 Если (!NodeLevelList::template Contains<NodeT>)
923   Завершает вызов без значения
924 Иначе
925   Объявляет — constexpr uint64_t Idx = uint64_t(NodeLevelList::template Index<NodeT>);
926   Операция — static_assert(NodeLevelList::template Contains<NodeT>);
927   Операция — static_assert(Idx < NumCacheLevels);
928   Записывает в mKeys[Idx] значение xyz & ~(NodeT::DIM-1)
929   Записывает в mNodes.template get<Idx>() значение const_cast<NodeT*>(node)
930   Если (IsLeafAndBypassLeafAPI<NodeT>)
931     Вызывает LeafCacheT::setBuffer(node->buffer().data())
```

<a id="sym-1876997"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::isHashed

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 937 · function

```
OPENVDB_FORCE_INLINE bool openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::isHashed(const Coord & xyz) const
```

AST · строки 937–951

```
939 Если (!NodeLevelList::template Contains<NodeT>)
939   Возвращает false
940 Если (std::is_same<NodeT, RootNodeT>::value)
941   Возвращает true
943 Иначе
944   Объявляет — constexpr uint64_t Idx = uint64_t(NodeLevelList::template Index<NodeT>);
945   Операция — static_assert(NodeLevelList::template Contains<NodeT>);
946   Операция — static_assert(Idx < NumCacheLevels + 1);
947   Возвращает (xyz[0] & ~Coord::ValueType(NodeT::DIM-1)) == mKeys[Idx][0] && (xyz[1] & ~Coord::ValueType(NodeT::DIM-1)) == mKeys[Idx][1] && (xyz[2] & ~Coord::ValueType(NodeT::DIM-1)) == mKeys[Idx][2]
```

<a id="sym-1876998"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::evalFirstIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 958 · function

```
OPENVDB_FORCE_INLINE auto openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::evalFirstIndex(OpT && op) const
```

AST · строки 958–967

```
960 Вызывает OPENVDB_ASSERT(BaseT::mTree)
962 Объявляет — [[maybe_unused]] const auto lock = this->lock();
964 Операция — using IndexT = std::integral_constant<std::size_t, 0>;
965 Операция — using RetT = typename std::invoke_result<OpT, IndexT>::type;
966 Возвращает openvdb::evalFirstIndex<0, NumCacheLevels+1>(op, RetT(NULL))
```

<a id="sym-1876999"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::evalFirstPred

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 975 · function

```
OPENVDB_FORCE_INLINE auto openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::evalFirstPred(PredT && pred,OpT && op) const
```

AST · строки 975–987

```
977 Вызывает OPENVDB_ASSERT(BaseT::mTree)
979 Объявляет — [[maybe_unused]] const auto lock = this->lock();
980 Операция — using RetT = typename std::invoke_result<OpT, RootNodeT*>::type;
981 Если (!std::is_same<RetT, void>::value)
982   Возвращает mNodes.evalFirstPred(pred, op, RetT(false))
984 Иначе
985   Возвращает mNodes.evalFirstPred(pred, op)
```

<a id="sym-1877000"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::evalFirstCached

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 995 · function

```
OPENVDB_FORCE_INLINE auto openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::evalFirstCached(const Coord & xyz,OpT && op) const
```

AST · строки 995–1004

```
997 Возвращает this->evalFirstPred([&](const auto Idx) -> bool { if constexpr(Idx < Start) return false; if constexpr(Idx > NumCacheLevels+1) return false; using NodeType = typename NodeLevelList::template Get<Idx>; return this->isHashed<NodeType>(xyz); }, op)
```

