# Записи 497001–498000

[По модулям](README.md) · [Предыдущий том](symbols-0497.md) · [Следующий том](symbols-0499.md)

<a id="sym-497001"></a>

## BodyShapeEditor::GetBodyLogic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 146 · prototype

```
std::shared_ptr<BodyLogic<float>> BodyShapeEditor::GetBodyLogic() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497347)

<a id="sym-497002"></a>

## BodyShapeEditor::GetGuiControlNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 148 · prototype

```
const std::vector<std::string> & BodyShapeEditor::GetGuiControlNames() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497348)

<a id="sym-497003"></a>

## BodyShapeEditor::GetRawControlNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 149 · prototype

```
const std::vector<std::string> & BodyShapeEditor::GetRawControlNames() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497349)

<a id="sym-497004"></a>

## BodyShapeEditor::UpdateGuiFromRawControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 152 · prototype

```
void BodyShapeEditor::UpdateGuiFromRawControls(State & state) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497299)

Комментарий исходника

```
! Estimate Gui from Raw controls
```

<a id="sym-497005"></a>

## BodyShapeEditor::RestoreState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 154 · prototype

```
std::shared_ptr<State> BodyShapeEditor::RestoreState(trio::BoundedIOStream * InputStream)
```

Реализация для этой записи пока не установлена.

<a id="sym-497006"></a>

## BodyShapeEditor::DumpState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 155 · prototype

```
void BodyShapeEditor::DumpState(const State & State,trio::BoundedIOStream * OutputStream)
```

[Разбор связанной реализации](symbols-0498.md#sym-497365)

<a id="sym-497007"></a>

## BodyShapeEditor::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 157 · prototype

```
void BodyShapeEditor::Solve(State & State,float priorWeight=1.0f,const int iterations=2) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497370)

<a id="sym-497008"></a>

## BodyShapeEditor::__anon4ec760ce0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 171 · function

```
BodyShapeEditor::__anon4ec760ce0102(const Eigen::Matrix<float, 3, -1>&, const Eigen::Matrix<float, 3, -1>&, int, float, std::vector<Eigen::Transform<float, 3, Eigen::Affine>>)
```

Лямбда AST · строки 171–171

```
167 Захват лямбды — []
171 Пустое тело функции.
```

<a id="sym-497009"></a>

## BodyShapeEditor::SolveForTemplateMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 166 · prototype

```
Vector<float> BodyShapeEditor::SolveForTemplateMesh(State & State,const Eigen::Ref<const Eigen::Matrix<float,3,-1>> InVertices,const FitToTargetOptions & fitToTargetOptions,av::ConstArrayView<float> inJointRotations={},Eigen::VectorXf vertexWeightsOverride={},IterationFunc func=[](const Eigen::Matrix<float,3,-1> &,const Eigen::Matrix<float,3,-1> &,int,float,std::vector<Eigen::Transform<float,3,Eigen::Affine>>){})
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5599](symbols-0498.md#sym-497363) · [строка 6366](symbols-0498.md#sym-497381)

<a id="sym-497010"></a>

## BodyShapeEditor::AdaptNeckSeam

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 177 · prototype

```
void BodyShapeEditor::AdaptNeckSeam(State & state,float laplacianWeight,int rings,int iterations,SeamLockSide lockSide=SeamLockSide::None)
```

[Разбор связанной реализации](symbols-0498.md#sym-497307)

Комментарий исходника

```
! AdaptNeckSeam smooths the neck seam via Laplacian relaxation on a ring
! band around the seam loop. See SeamLockSide in BodySolveConfiguration.h
! for the lock-side semantics. Default lockSide = None (seam free, both
! sides relax between outer pins).
```

<a id="sym-497011"></a>

## BodyShapeEditor::ComputeCameraFromLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 192 · prototype

```
CARBON_REENABLE_MS_WARNING Camera<float> BodyShapeEditor::ComputeCameraFromLandmarks(const std::vector<Eigen::Vector3f> & positions,int imageWidth=1024,int imageHeight=1024)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1612](symbols-0498.md#sym-497288)

<a id="sym-497012"></a>

## BodyShapeEditor::ComputeCameraFromLandmarksEx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 193 · prototype

```
FacePlaneResult BodyShapeEditor::ComputeCameraFromLandmarksEx(const std::vector<Eigen::Vector3f> & positions,int imageWidth=1024,int imageHeight=1024)
```

[Разбор связанной реализации](symbols-0498.md#sym-497222)

<a id="sym-497013"></a>

## BodyShapeEditor::ComputeOptimalLandmarkCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 194 · prototype

```
Camera<float> BodyShapeEditor::ComputeOptimalLandmarkCamera(const LandmarkConstraints2D<float> & landmarks,const Mesh<float> & targetMesh,const Eigen::Vector3f & targetOffset=Eigen::Vector3f::Zero ())
```

[Разбор связанной реализации](symbols-0498.md#sym-497288)

<a id="sym-497014"></a>

## BodyShapeEditor::ComputeOptimalLandmarkCameraEx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 198 · prototype

```
FacePlaneResult BodyShapeEditor::ComputeOptimalLandmarkCameraEx(const LandmarkConstraints2D<float> & landmarks,const Mesh<float> & targetMesh,const Eigen::Vector3f & targetOffset=Eigen::Vector3f::Zero (),const AABBTree<float> * aabbTree=nullptr)
```

[Разбор связанной реализации](symbols-0498.md#sym-497289)

<a id="sym-497015"></a>

## BodyShapeEditor::GetNumFaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 203 · prototype

```
int BodyShapeEditor::GetNumFaceVertices() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497287)

<a id="sym-497016"></a>

## BodyShapeEditor::SetFacePatchBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 205 · prototype

```
void BodyShapeEditor::SetFacePatchBlendModel(std::shared_ptr<PatchBlendModel<float>> facePatchModel)
```

[Разбор связанной реализации](symbols-0498.md#sym-497292)

<a id="sym-497017"></a>

## BodyShapeEditor::GetModelMeshExtents

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 207 · prototype

```
Eigen::Vector3f BodyShapeEditor::GetModelMeshExtents() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497293)

<a id="sym-497018"></a>

## BodyShapeEditor::SetTargetScaleAndRigidSolve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 209 · prototype

```
bool BodyShapeEditor::SetTargetScaleAndRigidSolve(State & state,const Eigen::Matrix<float,3,-1> & targetVertices,const BodySolveConfiguration & options)
```

[Разбор связанной реализации](symbols-0498.md#sym-497310)

<a id="sym-497019"></a>

## BodyShapeEditor::AlignToTargetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 218 · prototype

```
void BodyShapeEditor::AlignToTargetMesh(State & state,const BodyShapeEditorTarget & target)
```

[Разбор связанной реализации](symbols-0498.md#sym-497312)

Комментарий исходника

```
Fit the rig to a target scan via rigid (R=I) + uniform scale + translation.
Correspondence sources are auto-selected from what the target carries: face
landmarks/curves if a Landmarks2D is present, body keypoints if any are set.
Writes pose_rigid_root.tx/ty/tz and clears pose_rigid_pelvis.r*. No rotation
is ever applied — rigs and scans are expected to share a canonical orientation.
```

<a id="sym-497020"></a>

## BodyShapeEditor::__anon4ec760ce0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 229 · function

```
BodyShapeEditor::__anon4ec760ce0202(const Eigen::Matrix<float, 3, -1>&, const Eigen::Matrix<float, 3, -1>&, int, float, std::vector<Eigen::Transform<float, 3, Eigen::Affine>>)
```

Лямбда AST · строки 229–229

```
225 Захват лямбды — []
229 Пустое тело функции.
```

<a id="sym-497021"></a>

## BodyShapeEditor::SolveForArbitraryMeshWithICP

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 220 · prototype

```
Vector<float> BodyShapeEditor::SolveForArbitraryMeshWithICP(State & state,const BodyShapeEditorTarget & target,const BodySolveConfiguration & options,const std::vector<int> & lockedControlIndices={},IterationFunc iterationFunc=[](const Eigen::Matrix<float,3,-1> &,const Eigen::Matrix<float,3,-1> &,int,float,std::vector<Eigen::Transform<float,3,Eigen::Affine>>){})
```

[Разбор связанной реализации](symbols-0498.md#sym-497319)

<a id="sym-497022"></a>

## BodyShapeEditor::__anon4ec760ce0302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 239 · function

```
BodyShapeEditor::__anon4ec760ce0302(const Eigen::Matrix<float, 3, -1>&, const Eigen::Matrix<float, 3, -1>&, int, float, std::vector<Eigen::Transform<float, 3, Eigen::Affine>>)
```

Лямбда AST · строки 239–239

```
235 Захват лямбды — []
239 Пустое тело функции.
```

<a id="sym-497023"></a>

## BodyShapeEditor::SolveFace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 231 · prototype

```
void BodyShapeEditor::SolveFace(State & state,const BodyShapeEditorTarget & target,const BodySolveConfiguration & options,IterationFunc iterationFunc=[](const Eigen::Matrix<float,3,-1> &,const Eigen::Matrix<float,3,-1> &,int,float,std::vector<Eigen::Transform<float,3,Eigen::Affine>>){})
```

[Разбор связанной реализации](symbols-0498.md#sym-497326)

<a id="sym-497024"></a>

## BodyShapeEditor::__anon4ec760ce0402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 248 · function

```
BodyShapeEditor::__anon4ec760ce0402(const Eigen::Matrix<float, 3, -1>&, const Eigen::Matrix<float, 3, -1>&, int, float, std::vector<Eigen::Transform<float, 3, Eigen::Affine>>)
```

Лямбда AST · строки 248–248

```
246 Захват лямбды — []
248 Пустое тело функции.
```

<a id="sym-497025"></a>

## BodyShapeEditor::__anon4ec760ce0502

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 249 · function

```
BodyShapeEditor::__anon4ec760ce0502(int, int, const std::string&)
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — []
249 Пустое тело функции.
```

<a id="sym-497026"></a>

## BodyShapeEditor::RunPipeline

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 241 · prototype

```
void BodyShapeEditor::RunPipeline(State & state,const BodyShapeEditorTarget & target,const BodySolveConfiguration & defaultConfig,const std::vector<SolveStep> & steps,IterationFunc iterationFunc=[](const Eigen::Matrix<float,3,-1> &,const Eigen::Matrix<float,3,-1> &,int,float,std::vector<Eigen::Transform<float,3,Eigen::Affine>>){},std::function<void (int,int,const std::string &)> progressFunc=[](int,int,const std::string &){})
```

[Разбор связанной реализации](symbols-0498.md#sym-497328)

<a id="sym-497027"></a>

## BodyShapeEditor::RefineVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 251 · prototype

```
void BodyShapeEditor::RefineVertices(State & state,const BodyShapeEditorTarget & target,const BodySolveConfiguration & solveConfig)
```

[Разбор связанной реализации](symbols-0498.md#sym-497333)

<a id="sym-497028"></a>

## BodyShapeEditor::SetNeutralJointRotations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 256 · prototype

```
void BodyShapeEditor::SetNeutralJointRotations(State & state,av::ConstArrayView<float> inJointRotations)
```

[Разбор связанной реализации](symbols-0498.md#sym-497336)

<a id="sym-497029"></a>

## BodyShapeEditor::VolumetricallyFitHandAndFeetJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 258 · prototype

```
void BodyShapeEditor::VolumetricallyFitHandAndFeetJoints(State & state)
```

[Разбор связанной реализации](symbols-0498.md#sym-497338)

<a id="sym-497030"></a>

## BodyShapeEditor::SetNeutralJointsTranslations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 260 · prototype

```
void BodyShapeEditor::SetNeutralJointsTranslations(State & State,const Eigen::Ref<const Eigen::Matrix<float,3,-1>> InJoints)
```

[Разбор связанной реализации](symbols-0498.md#sym-497335)

<a id="sym-497031"></a>

## BodyShapeEditor::SetNeutralMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 261 · prototype

```
bool BodyShapeEditor::SetNeutralMesh(State & State,const Eigen::Ref<const Eigen::Matrix<float,3,-1>> inMesh) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497340)

<a id="sym-497032"></a>

## BodyShapeEditor::ResetPoseGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 263 · prototype

```
void BodyShapeEditor::ResetPoseGuiControls(State & State)
```

[Разбор связанной реализации](symbols-0498.md#sym-497341)

<a id="sym-497033"></a>

## BodyShapeEditor::ResetFaceState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 265 · prototype

```
void BodyShapeEditor::ResetFaceState(State & State)
```

[Разбор связанной реализации](symbols-0498.md#sym-497342)

<a id="sym-497034"></a>

## BodyShapeEditor::ClearJointDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 267 · prototype

```
void BodyShapeEditor::ClearJointDeltas(State & State)
```

[Разбор связанной реализации](symbols-0498.md#sym-497343)

<a id="sym-497035"></a>

## BodyShapeEditor::JointEstimator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 269 · prototype

```
const BodyJointEstimator & BodyShapeEditor::JointEstimator()
```

[Разбор связанной реализации](symbols-0498.md#sym-497304)

<a id="sym-497036"></a>

## BodyShapeEditor::UpdateMeasurementPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 271 · prototype

```
void BodyShapeEditor::UpdateMeasurementPoints(State & State) const
```

Реализация для этой записи пока не установлена.

<a id="sym-497037"></a>

## BodyShapeEditor::StateToDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 273 · prototype

```
void BodyShapeEditor::StateToDna(const State & State,dna::Writer * InOutDnaWriter,bool combinedBodyAndFace=false,bool usePosedJoints=false) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497373)

<a id="sym-497038"></a>

## BodyShapeEditor::NumJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 275 · prototype

```
int BodyShapeEditor::NumJoints() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497375)

<a id="sym-497039"></a>

## BodyShapeEditor::GetJointNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 276 · prototype

```
const std::vector<std::string> & BodyShapeEditor::GetJointNames() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497376)

<a id="sym-497040"></a>

## BodyShapeEditor::GetJointParentIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 277 · prototype

```
const std::vector<int> & BodyShapeEditor::GetJointParentIndices() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497377)

<a id="sym-497041"></a>

## BodyShapeEditor::GetNeutralJointTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 278 · prototype

```
void BodyShapeEditor::GetNeutralJointTransform(const State & State,std::uint16_t JointIndex,Eigen::Vector3f & OutJointTranslation,Eigen::Vector3f & OutJointRotation) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497378)

<a id="sym-497042"></a>

## BodyShapeEditor::GetNeutralJointTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 279 · prototype

```
void BodyShapeEditor::GetNeutralJointTransform(const std::vector<Eigen::Transform<float,3,Eigen::Affine>> & BindPoseMatrices,std::uint16_t JointIndex,Eigen::Vector3f & OutJointTranslation,Eigen::Vector3f & OutJointRotation) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497379)

<a id="sym-497043"></a>

## BodyShapeEditor::SetCustomGeometryToState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 281 · prototype

```
void BodyShapeEditor::SetCustomGeometryToState(State & state,std::shared_ptr<const BodyGeometry<float>> Geometry,bool Fit)
```

[Разбор связанной реализации](symbols-0498.md#sym-497381)

<a id="sym-497044"></a>

## BodyShapeEditor::GetVertexInfluenceWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 284 · prototype

```
void BodyShapeEditor::GetVertexInfluenceWeights(const State & state,std::vector<SparseMatrix<float>> & vertexInfluenceWeights) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497388)

Комментарий исходника

```
! calculate the skinning weights for the supplied body state at each lod; the body must have a skin weights pca present for this to work
```

<a id="sym-497045"></a>

## BodyShapeEditor::GetMaxSkinWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 287 · prototype

```
const std::vector<int> & BodyShapeEditor::GetMaxSkinWeights() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497284)

Комментарий исходника

```
! get the maximum number of skin weights for each joint at each LOD of the combined body model (by default this is set to 12, 8, 8, 4)
```

<a id="sym-497046"></a>

## BodyShapeEditor::SetMaxSkinWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 289 · prototype

```
void BodyShapeEditor::SetMaxSkinWeights(const std::vector<int> & MaxSkinWeights)
```

[Разбор связанной реализации](symbols-0498.md#sym-497285)

Комментарий исходника

```
! set the maximum number of skin weights for each joint at each LOD of the combined body model
```

<a id="sym-497047"></a>

## BodyShapeEditor::GetJointIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 291 · prototype

```
int BodyShapeEditor::GetJointIndex(const std::string & JointName) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497389)

<a id="sym-497048"></a>

## BodyShapeEditor::RigidAttachmentToBind

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 317 · prototype

```
Eigen::Matrix3Xf BodyShapeEditor::RigidAttachmentToBind(const State & state,const std::string & jointName,const Eigen::Ref<const Eigen::Matrix3Xf> & posedVertices) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497392)

Комментарий исходника

```
! Move `posedVertices` (in the state's current pose frame) back to the
! state's shape-adjusted bind frame, treating them as a rigid attachment
! to the joint named `jointName`. Useful for taking eyes / teeth meshes
! that the user provided on a fitted, posed character and converting
! them into the bind-frame inputs the PBM eyes/teeth fitter expects —
! cheaper and more accurate than a Procrustes guess because the rig
! state already tells us the transform.
!
! Works regardless of the state's `EvaluatePose` flag: both bind and
! world matrices are composed via `ComposePoseFrame` from the same
! evaluation, so callers can A-pose the body (`UpdateEvaluatePose(false)`)
! before invoking this — the head-joint un-skin still uses the
! fitted-pose transform implied by the state's GuiControls.
!
! The matrices used are NOT the static rig bind / world matrices —
! they're the per-state, shape-adjusted versions (JointDeltas + scale
! + root offset baked in). `FloorOffsetApplied` is forced off internally
! so the bind/world pair is self-consistent regardless of the caller's
! flag (floor offset is computed from the body's lowest Y vertex, which
! differs between linear and skeletal modes — mismatched Δ would inject
! a residual translation into the rigid transform).
!
! Returns an empty matrix when `jointName` is unknown or the state's
! joint matrices aren't populated.
```

<a id="sym-497049"></a>

## BodyShapeEditor::BindToRigidAttachment

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 326 · prototype

```
Eigen::Matrix3Xf BodyShapeEditor::BindToRigidAttachment(const State & state,const std::string & jointName,const Eigen::Ref<const Eigen::Matrix3Xf> & bindVertices) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497393)

Комментарий исходника

```
! Reverse direction: bind-frame vertices → current pose frame, treating
! them as a rigid attachment to `jointName`. Like `RigidAttachmentToBind`,
! this is independent of the state's `EvaluatePose` and
! `FloorOffsetApplied` flags.
```

<a id="sym-497050"></a>

## BodyShapeEditor::ComposePoseFrame

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 345 · prototype

```
PoseFrame BodyShapeEditor::ComposePoseFrame(const State & state) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497391)

Комментарий исходника

```
! Return the posed bind+world matrices implied by `state`'s GuiControls,
! regardless of `EvaluatePose`. With the flag on, returns the cached
! matrices off the state; with it off, re-runs the nonlinear evaluator
! on a throwaway clone (the cached `WorldMatrices` equal
! `JointBindMatrices` in that mode and would otherwise collapse
! `bind * world^-1` to identity).
```

<a id="sym-497051"></a>

## BodyShapeEditor::GetRegionNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 348 · prototype

```
const std::vector<std::string> & BodyShapeEditor::GetRegionNames() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497382)

Комментарий исходника

```
! @returns the region names
```

<a id="sym-497052"></a>

## BodyShapeEditor::Blend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 351 · prototype

```
bool BodyShapeEditor::Blend(State & state,int RegionIndex,const std::vector<std::pair<float,const State * >> & States,BodyAttribute Type)
```

[Разбор связанной реализации](symbols-0498.md#sym-497383)

Комментарий исходника

```
! Blends the states
```

<a id="sym-497053"></a>

## BodyShapeEditor::GetMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 354 · prototype

```
bool BodyShapeEditor::GetMeasurements(Eigen::Ref<const Eigen::Matrix<float,3,-1>> combinedBodyAndFaceVertices,Eigen::VectorXf & measurements,std::vector<std::string> & measurementNames) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497385)

Комментарий исходника

```
! Calculate measurements on the combined body vertices
```

<a id="sym-497054"></a>

## BodyShapeEditor::GetMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 357 · prototype

```
bool BodyShapeEditor::GetMeasurements(Eigen::Ref<const Eigen::Matrix<float,3,-1>> faceVertices,Eigen::Ref<const Eigen::Matrix<float,3,-1>> bodyVertices,Eigen::VectorXf & measurements,std::vector<std::string> & measurementNames) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497386)

Комментарий исходника

```
! Calculate measurements on the body and face vertices
```

<a id="sym-497055"></a>

## BodyShapeEditor::GetNumLOD0MeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 360 · prototype

```
int BodyShapeEditor::GetNumLOD0MeshVertices(bool bInCombined) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497277)

Комментарий исходника

```
! Get the number of mesh vertices for LOD 0, either for the standalone body, or the combined body
```

<a id="sym-497056"></a>

## BodyShapeEditor::GetMeshTriangles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 363 · prototype

```
const Eigen::Matrix<int,3,-1> & BodyShapeEditor::GetMeshTriangles(int lod) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497278)

Комментарий исходника

```
! Get the mesh triangle indices for LOD
```

<a id="sym-497057"></a>

## BodyShapeEditor::GetPartWeightNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 366 · prototype

```
std::vector<std::string> BodyShapeEditor::GetPartWeightNames() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497279)

Комментарий исходника

```
! Get the names of all available part weights (masks)
```

<a id="sym-497058"></a>

## BodyShapeEditor::GetPartWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 369 · prototype

```
const VertexWeights<float> * BodyShapeEditor::GetPartWeight(const std::string & name) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497280)

Комментарий исходника

```
! Get a specific part weight by name, returns nullptr if not found
```

<a id="sym-497059"></a>

## BodyShapeEditor::SetBodyBlendMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 374 · prototype

```
void BodyShapeEditor::SetBodyBlendMask(const VertexWeights<float> & mask)
```

[Разбор связанной реализации](symbols-0498.md#sym-497281)

Комментарий исходника

```
! Set the body-blend mask (alpha=1 pure body, alpha=0 pure face, soft ramp
! across the neck seam). Used by AdaptNeckSeam to define pinned boundary
! values outside the ring band. Indexed against combined-mesh vertices.
```

<a id="sym-497060"></a>

## BodyShapeEditor::GetBodyBlendMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 375 · prototype

```
const VertexWeights<float> * BodyShapeEditor::GetBodyBlendMask() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497282)

<a id="sym-497061"></a>

## BodyShapeEditor::GetKeypoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 378 · prototype

```
const std::vector<Keypoint> & BodyShapeEditor::GetKeypoints() const
```

Комментарий исходника

```
! Get the list of default keypoints
```

<a id="sym-497062"></a>

## BodyShapeEditor::UpdateSkinningAndRBF

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 381 · prototype

```
void BodyShapeEditor::UpdateSkinningAndRBF(const Eigen::VectorXf & rawControls,const Eigen::VectorXf & joints,std::shared_ptr<BodyGeometry<float>> poseLogic,std::shared_ptr<BodyLogic<float>> poseGeometry) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497305)

<a id="sym-497063"></a>

## BodyShapeEditor::ComputePosedRBFJointGroups

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 386 · prototype

```
void BodyShapeEditor::ComputePosedRBFJointGroups(const State & State,dna::Writer * InOutDnaWriter) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497371)

Комментарий исходника

```
! Compute re-linearized RBF joint group values for posed DNA export.
! Evaluates the Jacobian of WorldMatrices w.r.t. RBF controls at the current pose operating point
! using central finite differences, then writes the result to the DNA writer.
```

<a id="sym-497064"></a>

## BodyShapeEditor::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 397 · prototype

```
BodyShapeEditor::State::State()
```

[Разбор связанной реализации](symbols-0498.md#sym-497223)

<a id="sym-497065"></a>

## BodyShapeEditor::State::~State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 400 · prototype

```
BodyShapeEditor::State::~State()
```

[Разбор связанной реализации](symbols-0498.md#sym-497224)

<a id="sym-497066"></a>

## BodyShapeEditor::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 401 · prototype

```
BodyShapeEditor::State::State(const State &)
```

[Разбор связанной реализации](symbols-0498.md#sym-497225)

<a id="sym-497067"></a>

## BodyShapeEditor::State::GetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 403 · prototype

```
const Mesh<float> & BodyShapeEditor::State::GetMesh(int lod) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497256)

<a id="sym-497068"></a>

## BodyShapeEditor::State::GetJointBindMatrices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 404 · prototype

```
const std::vector<Eigen::Transform<float,3,Eigen::Affine>> & BodyShapeEditor::State::GetJointBindMatrices() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497257)

<a id="sym-497069"></a>

## BodyShapeEditor::State::GetWorldMatrices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 405 · prototype

```
const std::vector<Eigen::Transform<float,3,Eigen::Affine>> & BodyShapeEditor::State::GetWorldMatrices() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497258)

<a id="sym-497070"></a>

## BodyShapeEditor::State::GetNamedConstraintMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 406 · prototype

```
const Eigen::VectorX<float> & BodyShapeEditor::State::GetNamedConstraintMeasurements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-497071"></a>

## BodyShapeEditor::State::GetCustomPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 407 · prototype

```
const Eigen::VectorX<float> & BodyShapeEditor::State::GetCustomPose() const
```

Реализация для этой записи пока не установлена.

<a id="sym-497072"></a>

## BodyShapeEditor::State::GetContourVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 408 · prototype

```
Eigen::Matrix3Xf BodyShapeEditor::State::GetContourVertices(int ConstraintIndex) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497260)

<a id="sym-497073"></a>

## BodyShapeEditor::State::GetContourDebugVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 409 · prototype

```
Eigen::Matrix3Xf BodyShapeEditor::State::GetContourDebugVertices(int ConstraintIndex) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497261)

<a id="sym-497074"></a>

## BodyShapeEditor::State::Reset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 411 · prototype

```
void BodyShapeEditor::State::Reset()
```

[Разбор связанной реализации](symbols-0498.md#sym-497262)

<a id="sym-497075"></a>

## BodyShapeEditor::State::GetConstraintNum

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 413 · prototype

```
int BodyShapeEditor::State::GetConstraintNum() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497263)

<a id="sym-497076"></a>

## BodyShapeEditor::State::GetConstraintName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 414 · prototype

```
const std::string & BodyShapeEditor::State::GetConstraintName(int ConstraintIndex) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497264)

<a id="sym-497077"></a>

## BodyShapeEditor::State::GetConstraintTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 416 · prototype

```
bool BodyShapeEditor::State::GetConstraintTarget(int ConstraintIndex,float & OutTarget) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497265)

<a id="sym-497078"></a>

## BodyShapeEditor::State::SetConstraintTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 417 · prototype

```
void BodyShapeEditor::State::SetConstraintTarget(int ConstraintIndex,float Target)
```

[Разбор связанной реализации](symbols-0498.md#sym-497267)

<a id="sym-497079"></a>

## BodyShapeEditor::State::RemoveConstraintTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 418 · prototype

```
void BodyShapeEditor::State::RemoveConstraintTarget(int ConstraintIndex)
```

[Разбор связанной реализации](symbols-0498.md#sym-497269)

<a id="sym-497080"></a>

## BodyShapeEditor::State::SetVertexInfluenceWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 420 · prototype

```
void BodyShapeEditor::State::SetVertexInfluenceWeights(const SparseMatrix<float> & vertexInfluenceWeights)
```

[Разбор связанной реализации](symbols-0498.md#sym-497232)

<a id="sym-497081"></a>

## BodyShapeEditor::State::VertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 422 · prototype

```
float BodyShapeEditor::State::VertexDeltaScale() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497233)

<a id="sym-497082"></a>

## BodyShapeEditor::State::SetVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 423 · prototype

```
void BodyShapeEditor::State::SetVertexDeltaScale(float VertexDeltaScale)
```

[Разбор связанной реализации](symbols-0498.md#sym-497234)

<a id="sym-497083"></a>

## BodyShapeEditor::State::GetVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 425 · prototype

```
const Eigen::Matrix<float,3,-1> & BodyShapeEditor::State::GetVertexDeltas() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497252)

<a id="sym-497084"></a>

## BodyShapeEditor::State::SetVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 426 · prototype

```
void BodyShapeEditor::State::SetVertexDeltas(const Eigen::Matrix<float,3,-1> & vertexDeltas)
```

[Разбор связанной реализации](symbols-0498.md#sym-497253)

<a id="sym-497085"></a>

## BodyShapeEditor::State::GetBodySeamDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 427 · prototype

```
const Eigen::Matrix<float,3,-1> & BodyShapeEditor::State::GetBodySeamDelta() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497254)

<a id="sym-497086"></a>

## BodyShapeEditor::State::SetBodySeamDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 428 · prototype

```
void BodyShapeEditor::State::SetBodySeamDelta(const Eigen::Matrix<float,3,-1> & delta)
```

[Разбор связанной реализации](symbols-0498.md#sym-497255)

<a id="sym-497087"></a>

## BodyShapeEditor::State::SetSymmetry

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 430 · prototype

```
void BodyShapeEditor::State::SetSymmetry(const bool sym)
```

[Разбор связанной реализации](symbols-0498.md#sym-497226)

<a id="sym-497088"></a>

## BodyShapeEditor::State::GetSymmetric

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 431 · prototype

```
bool BodyShapeEditor::State::GetSymmetric() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497227)

<a id="sym-497089"></a>

## BodyShapeEditor::State::SetSemanticWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 432 · prototype

```
void BodyShapeEditor::State::SetSemanticWeight(float weight)
```

[Разбор связанной реализации](symbols-0498.md#sym-497229)

<a id="sym-497090"></a>

## BodyShapeEditor::State::GetSemanticWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 433 · prototype

```
float BodyShapeEditor::State::GetSemanticWeight()
```

[Разбор связанной реализации](symbols-0498.md#sym-497228)

<a id="sym-497091"></a>

## BodyShapeEditor::State::GetApplyFloorOffset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 435 · prototype

```
bool BodyShapeEditor::State::GetApplyFloorOffset() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497230)

<a id="sym-497092"></a>

## BodyShapeEditor::State::SetApplyFloorOffset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 436 · prototype

```
void BodyShapeEditor::State::SetApplyFloorOffset(bool floorOffset)
```

[Разбор связанной реализации](symbols-0498.md#sym-497231)

<a id="sym-497093"></a>

## BodyShapeEditor::State::GetEvaluatePose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 438 · prototype

```
bool BodyShapeEditor::State::GetEvaluatePose() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497235)

<a id="sym-497094"></a>

## BodyShapeEditor::State::SetGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 443 · prototype

```
void BodyShapeEditor::State::SetGuiControls(const Eigen::VectorXf & guiControls)
```

[Разбор связанной реализации](symbols-0498.md#sym-497236)

<a id="sym-497095"></a>

## BodyShapeEditor::State::GetGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 444 · prototype

```
const Eigen::VectorXf & BodyShapeEditor::State::GetGuiControls() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497237)

<a id="sym-497096"></a>

## BodyShapeEditor::State::GetRawControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 445 · prototype

```
const Eigen::VectorXf & BodyShapeEditor::State::GetRawControls() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497238)

<a id="sym-497097"></a>

## BodyShapeEditor::State::GetUniformScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 447 · prototype

```
float BodyShapeEditor::State::GetUniformScale() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497239)

<a id="sym-497098"></a>

## BodyShapeEditor::State::SetUniformScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 448 · prototype

```
void BodyShapeEditor::State::SetUniformScale(float scale)
```

[Разбор связанной реализации](symbols-0498.md#sym-497240)

<a id="sym-497099"></a>

## BodyShapeEditor::State::SetLockedControlIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 450 · prototype

```
void BodyShapeEditor::State::SetLockedControlIndices(const std::vector<int> & indices)
```

[Разбор связанной реализации](symbols-0498.md#sym-497241)

<a id="sym-497100"></a>

## BodyShapeEditor::State::ClearLockedControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 451 · prototype

```
void BodyShapeEditor::State::ClearLockedControls()
```

[Разбор связанной реализации](symbols-0498.md#sym-497242)

<a id="sym-497101"></a>

## BodyShapeEditor::State::GetLockedControlIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 452 · prototype

```
const std::vector<int> & BodyShapeEditor::State::GetLockedControlIndices() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497243)

<a id="sym-497102"></a>

## BodyShapeEditor::State::GetFaceState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 454 · prototype

```
PatchBlendModel<float>::State * BodyShapeEditor::State::GetFaceState()
```

[Разбор связанной реализации](symbols-0498.md#sym-497244)

<a id="sym-497103"></a>

## BodyShapeEditor::State::GetFaceState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 455 · prototype

```
const PatchBlendModel<float>::State * BodyShapeEditor::State::GetFaceState() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497245)

<a id="sym-497104"></a>

## BodyShapeEditor::State::GetFaceBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 457 · prototype

```
float BodyShapeEditor::State::GetFaceBlend() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497246)

<a id="sym-497105"></a>

## BodyShapeEditor::State::SetFaceBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 458 · prototype

```
void BodyShapeEditor::State::SetFaceBlend(float blend)
```

[Разбор связанной реализации](symbols-0498.md#sym-497247)

<a id="sym-497106"></a>

## BodyShapeEditor::State::GetPoseBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 460 · prototype

```
float BodyShapeEditor::State::GetPoseBlend() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497248)

<a id="sym-497107"></a>

## BodyShapeEditor::State::SetPoseBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 461 · prototype

```
void BodyShapeEditor::State::SetPoseBlend(float blend)
```

[Разбор связанной реализации](symbols-0498.md#sym-497249)

<a id="sym-497108"></a>

## BodyShapeEditor::State::GetSeamBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 465 · prototype

```
float BodyShapeEditor::State::GetSeamBlend() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497250)

Комментарий исходника

```
! Scales the BodySeamDelta contribution at evaluation time. Not serialized
! (always defaults to 1.0 on load, like PoseBlend). Clamped to [0,1].
```

<a id="sym-497109"></a>

## BodyShapeEditor::State::SetSeamBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 466 · prototype

```
void BodyShapeEditor::State::SetSeamBlend(float blend)
```

[Разбор связанной реализации](symbols-0498.md#sym-497251)

<a id="sym-497110"></a>

## BodyShapeEditor::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 469 · prototype

```
BodyShapeEditor::State::State(State &&)
```

Явное объявление · строки 469–469

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-497111"></a>

## BodyShapeEditor::State::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 470 · prototype

```
State & BodyShapeEditor::State::operator =(State &&)
```

Явное объявление · строки 470–470

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-497112"></a>

## BodyShapeEditor::State::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 471 · prototype

```
State & BodyShapeEditor::State::operator =(const State &)
```

Явное объявление · строки 471–471

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-497113"></a>

## BodyShapeEditorTarget::BodyShapeEditorTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 33 · prototype

```
BodyShapeEditorTarget::BodyShapeEditorTarget()
```

[Разбор связанной реализации](symbols-0498.md#sym-497395)

<a id="sym-497114"></a>

## BodyShapeEditorTarget::~BodyShapeEditorTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 34 · prototype

```
BodyShapeEditorTarget::~BodyShapeEditorTarget()
```

[Разбор связанной реализации](symbols-0498.md#sym-497396)

<a id="sym-497115"></a>

## BodyShapeEditorTarget::BodyShapeEditorTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 35 · prototype

```
BodyShapeEditorTarget::BodyShapeEditorTarget(const BodyShapeEditorTarget &)
```

[Разбор связанной реализации](symbols-0498.md#sym-497397)

<a id="sym-497116"></a>

## BodyShapeEditorTarget::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 36 · prototype

```
BodyShapeEditorTarget & BodyShapeEditorTarget::operator =(const BodyShapeEditorTarget &)
```

[Разбор связанной реализации](symbols-0498.md#sym-497398)

<a id="sym-497117"></a>

## BodyShapeEditorTarget::BodyShapeEditorTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 37 · prototype

```
BodyShapeEditorTarget::BodyShapeEditorTarget(BodyShapeEditorTarget &&)
```

[Разбор связанной реализации](symbols-0498.md#sym-497399)

<a id="sym-497118"></a>

## BodyShapeEditorTarget::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 38 · prototype

```
BodyShapeEditorTarget & BodyShapeEditorTarget::operator =(BodyShapeEditorTarget &&)
```

[Разбор связанной реализации](symbols-0498.md#sym-497400)

<a id="sym-497119"></a>

## BodyShapeEditorTarget::SetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 40 · prototype

```
BodyShapeEditorTarget & BodyShapeEditorTarget::SetMesh(MeshSlot slot,std::shared_ptr<const Mesh<float>> mesh)
```

[Разбор связанной реализации](symbols-0498.md#sym-497401)

<a id="sym-497120"></a>

## BodyShapeEditorTarget::AddKeypoint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 41 · prototype

```
BodyShapeEditorTarget & BodyShapeEditorTarget::AddKeypoint(int vertex,Eigen::Vector3f pos)
```

[Разбор связанной реализации](symbols-0498.md#sym-497402)

<a id="sym-497121"></a>

## BodyShapeEditorTarget::AddJointCorrespondence

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 42 · prototype

```
BodyShapeEditorTarget & BodyShapeEditorTarget::AddJointCorrespondence(int vertex,Eigen::Vector3f pos)
```

[Разбор связанной реализации](symbols-0498.md#sym-497403)

<a id="sym-497122"></a>

## BodyShapeEditorTarget::SetLandmarks2D

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 43 · prototype

```
BodyShapeEditorTarget & BodyShapeEditorTarget::SetLandmarks2D(std::shared_ptr<LandmarkConstraints2D<float>> lm)
```

[Разбор связанной реализации](symbols-0498.md#sym-497404)

<a id="sym-497123"></a>

## BodyShapeEditorTarget::AddViewportConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 44 · prototype

```
BodyShapeEditorTarget & BodyShapeEditorTarget::AddViewportConstraints(Eigen::Matrix4f mvp,std::vector<Constraint2D> c)
```

[Разбор связанной реализации](symbols-0498.md#sym-497405)

<a id="sym-497124"></a>

## BodyShapeEditorTarget::AddViewportConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 45 · prototype

```
BodyShapeEditorTarget & BodyShapeEditorTarget::AddViewportConstraints(std::vector<ViewportConstraints2D> list)
```

[Разбор связанной реализации](symbols-0498.md#sym-497406)

<a id="sym-497125"></a>

## BodyShapeEditorTarget::SetJointRotations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 46 · prototype

```
BodyShapeEditorTarget & BodyShapeEditorTarget::SetJointRotations(av::ConstArrayView<float> jointRotations)
```

[Разбор связанной реализации](symbols-0498.md#sym-497407)

<a id="sym-497126"></a>

## BodyShapeEditorTarget::MeshFor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 50 · prototype

```
std::shared_ptr<const Mesh<float>> BodyShapeEditorTarget::MeshFor(MeshSlot slot) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497408)

Комментарий исходника

```
Returns the mesh set on `slot` if present, otherwise the first-set slot's mesh
(the "primary" mesh). Returns nullptr if no slot is set.
```

<a id="sym-497127"></a>

## BodyShapeEditorTarget::PrimaryMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 52 · prototype

```
std::shared_ptr<const Mesh<float>> BodyShapeEditorTarget::PrimaryMesh() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497409)

Комментарий исходника

```
Shortcut: first-set slot's mesh, or nullptr if no slot set.
```

<a id="sym-497128"></a>

## BodyShapeEditorTarget::HasMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 53 · prototype

```
bool BodyShapeEditorTarget::HasMesh(MeshSlot slot) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497410)

<a id="sym-497129"></a>

## BodyShapeEditorTarget::HasAnyMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 54 · prototype

```
bool BodyShapeEditorTarget::HasAnyMesh() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497411)

<a id="sym-497130"></a>

## BodyShapeEditorTarget::Keypoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 56 · prototype

```
const std::vector<std::pair<int,Eigen::Vector3f>> & BodyShapeEditorTarget::Keypoints() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497412)

<a id="sym-497131"></a>

## BodyShapeEditorTarget::Joints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 57 · prototype

```
const std::vector<std::pair<int,Eigen::Vector3f>> & BodyShapeEditorTarget::Joints() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497413)

<a id="sym-497132"></a>

## BodyShapeEditorTarget::JointRotations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 58 · prototype

```
av::ConstArrayView<float> BodyShapeEditorTarget::JointRotations() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497416)

<a id="sym-497133"></a>

## BodyShapeEditorTarget::Viewports

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 59 · prototype

```
const std::vector<ViewportConstraints2D> & BodyShapeEditorTarget::Viewports() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497414)

<a id="sym-497134"></a>

## BodyShapeEditorTarget::Landmarks2D

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 60 · prototype

```
std::shared_ptr<LandmarkConstraints2D<float>> BodyShapeEditorTarget::Landmarks2D() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497415)

<a id="sym-497135"></a>

## BodyShapeEditorTarget::NonDegenerateMaskFor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditorTarget.h, строка 69 · prototype

```
const Eigen::VectorXf & BodyShapeEditorTarget::NonDegenerateMaskFor(MeshSlot slot) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497417)

Комментарий исходника

```
Per-vertex weight mask (0 / 1) flagging non-degenerate target vertices.
Computed and cached automatically when SetMesh is called: a vertex's
mask is 0 iff every incident triangle has area < minArea (default 1e-8
in mesh units), 1 otherwise. Solvers can feed this straight into
ICPConstraints::SetTargetWeights or LandmarkConstraints to skip pinch
points / collapsed verts that survived a noisy reconstruction.
Returns an empty vector when the slot has no mesh.
```

<a id="sym-497136"></a>

## BodySolveConfiguration::BodySolveConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodySolveConfiguration.h, строка 28 · prototype

```
BodySolveConfiguration::BodySolveConfiguration()
```

Реализация для этой записи пока не установлена.

<a id="sym-497137"></a>

## BodySolveConfiguration::BodySolveConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodySolveConfiguration.h, строка 29 · prototype

```
BodySolveConfiguration::BodySolveConfiguration(Configuration body,Configuration face,Configuration refinement)
```

[Разбор связанной реализации](symbols-0498.md#sym-497419)

<a id="sym-497138"></a>

## CreateBodySolveConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodySolveConfiguration.h, строка 93 · prototype

```
Configuration CreateBodySolveConfig()
```

[Разбор связанной реализации](symbols-0498.md#sym-497420)

<a id="sym-497139"></a>

## CreateFaceSolveConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodySolveConfiguration.h, строка 94 · prototype

```
Configuration CreateFaceSolveConfig()
```

[Разбор связанной реализации](symbols-0498.md#sym-497421)

<a id="sym-497140"></a>

## CreateRefinementConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodySolveConfiguration.h, строка 95 · prototype

```
Configuration CreateRefinementConfig()
```

[Разбор связанной реализации](symbols-0498.md#sym-497422)

<a id="sym-497141"></a>

## SolveConfigurationToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodySolveConfiguration.h, строка 97 · prototype

```
JsonElement SolveConfigurationToJson(const BodySolveConfiguration & cfg)
```

[Разбор связанной реализации](symbols-0498.md#sym-497425)

<a id="sym-497142"></a>

## SolveConfigurationFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodySolveConfiguration.h, строка 98 · prototype

```
bool SolveConfigurationFromJson(BodySolveConfiguration & cfg,const JsonElement & json)
```

[Разбор связанной реализации](symbols-0498.md#sym-497426)

<a id="sym-497143"></a>

## ControlGroupsToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodySolveConfiguration.h, строка 100 · prototype

```
JsonElement ControlGroupsToJson(const std::map<std::string,std::vector<int>> & groups)
```

[Разбор связанной реализации](symbols-0498.md#sym-497423)

<a id="sym-497144"></a>

## ControlGroupsFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodySolveConfiguration.h, строка 101 · prototype

```
bool ControlGroupsFromJson(std::map<std::string,std::vector<int>> & groups,const JsonElement & json)
```

[Разбор связанной реализации](symbols-0498.md#sym-497424)

<a id="sym-497145"></a>

## PipelineToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodySolveConfiguration.h, строка 109 · prototype

```
JsonElement PipelineToJson(const std::vector<SolveStep> & steps)
```

[Разбор связанной реализации](symbols-0498.md#sym-497434)

Комментарий исходника

```
Pipeline JSON is versioned. New writes emit version:2 with targetSlot as int.
Legacy (version unset / <2) input is migrated:
- targetMeshName string → targetSlot enum
- runScale=true → runAlign=true, alignLockScale=false
- configPreset (name ref) → dropped (no preset table in v2)
- legacy maskName / masks arrays merged into maskNames
```

<a id="sym-497146"></a>

## PipelineFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodySolveConfiguration.h, строка 110 · prototype

```
bool PipelineFromJson(std::vector<SolveStep> & steps,const JsonElement & json)
```

[Разбор связанной реализации](symbols-0498.md#sym-497435)

<a id="sym-497147"></a>

## PipelinePresetsToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodySolveConfiguration.h, строка 112 · prototype

```
JsonElement PipelinePresetsToJson(const std::map<std::string,std::vector<SolveStep>> & pipelines)
```

[Разбор связанной реализации](symbols-0498.md#sym-497436)

<a id="sym-497148"></a>

## PipelinePresetsFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodySolveConfiguration.h, строка 113 · prototype

```
bool PipelinePresetsFromJson(std::map<std::string,std::vector<SolveStep>> & pipelines,const JsonElement & json)
```

[Разбор связанной реализации](symbols-0498.md#sym-497437)

<a id="sym-497149"></a>

## SavePipelineBundle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/PipelineBundle.h, строка 41 · prototype

```
bool SavePipelineBundle(const std::string & jsonPath,const PipelineBundle & bundle)
```

[Разбор связанной реализации](symbols-0498.md#sym-497444)

Комментарий исходника

```
Write <jsonPath> (JSON config) + <jsonPath>.masks.bin (binary weights sidecar).
Returns true on success. If the mask map is empty the binary sidecar is not written.
```

<a id="sym-497150"></a>

## LoadPipelineBundle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/PipelineBundle.h, строка 52 · prototype

```
bool LoadPipelineBundle(const std::string & jsonPath,BodyShapeEditor * bse,PipelineBundle & bundle)
```

[Разбор связанной реализации](symbols-0498.md#sym-497445)

Комментарий исходника

```
Read <jsonPath> (JSON config) and its companion <jsonPath>.masks.bin if present,
falling back to any JSON-embedded `masks` / `externalMasks` object when the
binary sidecar is missing.

If `bse` is non-null its part weights are ingested into bundle.masks (padded
to the body vertex count). This mirrors the behaviour of the scan-fitting
app's MaskLibrary so callers don't have to know which masks are user-authored
and which come from BSE parts — everything resolves through bundle.masks by
name.
```

<a id="sym-497151"></a>

## SerializeEigenMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/SerializationHelper.h, строка 16 · function

```
void SerializeEigenMatrix(MHCBinaryOutputArchive & archive,trio::BoundedIOStream * OutputStream,const Eigen::Matrix<T,R,C> & mat)
```

AST с фрагментами · строки 16–40

```
18 Объявляет — const MHCBinaryOutputArchive::SizeType rows = (MHCBinaryOutputArchive::SizeType)mat.rows();
19 Объявляет — const MHCBinaryOutputArchive::SizeType cols = (MHCBinaryOutputArchive::SizeType)mat.cols();
20 Вызывает archive(rows)
21 Вызывает archive(cols)
22 Ветка препроцессора — #ifdef TARGET_LITTLE_ENDIAN
23   Если (archive.endianness() == terse::Endianness::Little)
25     Если (archive.endianness() == terse::Endianness::Big)
28       Вызывает OutputStream->write(reinterpret_cast<const char*>(mat.data()), sizeof(T) * rows * cols)
30     Иначе
32       Цикл — for (int r = 0; r < mat.rows(); ++r)
34         Цикл — for (int c = 0; c < mat.cols(); ++c)
36           Вызывает archive(mat(r, c))
```

<a id="sym-497152"></a>

## DeserializeEigenMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/SerializationHelper.h, строка 43 · function

```
void DeserializeEigenMatrix(MHCBinaryInputArchive & archive,trio::BoundedIOStream * InputStream,Eigen::Matrix<T,R,C> & mat)
```

AST с фрагментами · строки 43–80

```
45 Объявляет — MHCBinaryInputArchive::SizeType rows{};
46 Объявляет — MHCBinaryInputArchive::SizeType cols{};
47 Вызывает archive(rows)
48 Вызывает archive(cols)
49 Если (R >= 0)
50   Если (rows != (MHCBinaryInputArchive::SizeType)R)
52     Вызывает CARBON_CRITICAL("Invalid row size for eigen matrix. expected {} but got {}", R, rows)
55 Если (C >= 0)
56   Если (cols != (MHCBinaryInputArchive::SizeType)C)
58     Вызывает CARBON_CRITICAL("Invalid col size for eigen matrix. expected {} but got {}", C, cols)
61 Вызывает mat.resize(rows, cols)
62 Ветка препроцессора — #ifdef TARGET_LITTLE_ENDIAN
63   Если (archive.endianness() == terse::Endianness::Little)
65     Если (archive.endianness() == terse::Endianness::Big)
68       Вызывает InputStream->read(reinterpret_cast<char*>(mat.data()), sizeof(T) * rows * cols)
70     Иначе
72       Цикл — for (int r = 0; r < mat.rows(); ++r)
74         Цикл — for (int c = 0; c < mat.cols(); ++c)
76           Вызывает archive(mat(r, c))
```

<a id="sym-497153"></a>

## WeightSchedule::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/WeightSchedule.h, строка 20 · function

```
float WeightSchedule::Evaluate(int iter,int totalIters) const
```

AST · строки 20–28

```
22 Если (curve == ScheduleCurve::Static || totalIters <= 1)
22   Возвращает start
23 Объявляет — const float t = std::clamp(float(iter) / float(totalIters - 1), 0.0f, 1.0f);
24 Объявляет — float c = t;
25 Если (curve == ScheduleCurve::Quadratic)
25   Записывает в c значение t * t
26 Иначе
26   Если (curve == ScheduleCurve::Log)
26     Записывает в c значение std::log(1.0f + t * 9.0f) / std::log(10.0f)
27 Возвращает start + (end - start) * c
```

<a id="sym-497154"></a>

## WeightSchedule::ToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/WeightSchedule.h, строка 30 · function

```
JsonElement WeightSchedule::ToJson() const
```

AST · строки 30–40

```
32 Объявляет — JsonElement j(JsonElement::JsonType::Object);
33 Вызывает j.Insert("start", JsonElement(static_cast<double>(start)))
34 Если (curve != ScheduleCurve::Static)
36   Вызывает j.Insert("end", JsonElement(static_cast<double>(end)))
37   Вызывает j.Insert("curve", JsonElement(CurveToString(curve)))
39 Возвращает j
```

<a id="sym-497155"></a>

## WeightSchedule::FromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/WeightSchedule.h, строка 42 · function

```
void WeightSchedule::FromJson(const JsonElement & j)
```

AST · строки 42–52

```
44 Если (!j.IsObject())
44   Завершает вызов без значения
45 Если (j.Contains("start"))
45   Записывает в start значение j["start"].Value<float>()
46 Если (j.Contains("end"))
46   Записывает в end значение j["end"].Value<float>()
47 Если (j.Contains("curve"))
48   Записывает в curve значение CurveFromString(j["curve"].String())
49 Иначе
50   Записывает в curve значение ScheduleCurve::Static
51 Если (curve == ScheduleCurve::Static)
51   Записывает в end значение start
```

<a id="sym-497156"></a>

## WeightSchedule::CurveToString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/WeightSchedule.h, строка 54 · function

```
const char * WeightSchedule::CurveToString(ScheduleCurve c)
```

AST · строки 54–62

```
56 Выбор ветви — switch (c)
57   Ветка ScheduleCurve::Linear
57     Возвращает "linear"
58   Ветка ScheduleCurve::Quadratic
58     Возвращает "quadratic"
59   Ветка ScheduleCurve::Log
59     Возвращает "log"
60   Ветка default
60     Возвращает "static"
```

<a id="sym-497157"></a>

## WeightSchedule::CurveFromString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/WeightSchedule.h, строка 64 · function

```
ScheduleCurve WeightSchedule::CurveFromString(const std::string & s)
```

AST · строки 64–70

```
66 Если (s == "linear")
66   Возвращает ScheduleCurve::Linear
67 Если (s == "quadratic")
67   Возвращает ScheduleCurve::Quadratic
68 Если (s == "log")
68   Возвращает ScheduleCurve::Log
69 Возвращает ScheduleCurve::Static
```

<a id="sym-497158"></a>

## BodyJointEstimator::BodyJointEstimator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 21 · function

```
BodyJointEstimator::BodyJointEstimator(BodyJointEstimator && other)
```

AST · строки 21–24

```
22 Инициализирует — : m(std::exchange(other.m, nullptr))
23 Пустое тело функции.
```

<a id="sym-497159"></a>

## BodyJointEstimator::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 26 · function

```
BodyJointEstimator & BodyJointEstimator::operator =(BodyJointEstimator && other)
```

Границы Ctags · строки 26–33

```
28 Если (this != &other)
30   Записывает в m значение std::exchange(other.m, nullptr)
32 Возвращает *this
```

<a id="sym-497160"></a>

## BodyJointEstimator::BodyJointEstimator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 35 · function

```
BodyJointEstimator::BodyJointEstimator(const BodyJointEstimator & other)
```

AST · строки 35–38

```
36 Инициализирует — : m(new Private(*other.m))
37 Пустое тело функции.
```

<a id="sym-497161"></a>

## BodyJointEstimator::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 40 · function

```
BodyJointEstimator & BodyJointEstimator::operator =(const BodyJointEstimator & other)
```

Границы Ctags · строки 40–47

```
42 Если (this != &other)
44   Записывает в *m значение *other.m
46 Возвращает *this
```

<a id="sym-497162"></a>

## BodyJointEstimator::~BodyJointEstimator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 49 · function

```
BodyJointEstimator::~BodyJointEstimator()
```

AST · строки 49–52

```
51 Операция — delete m
```

<a id="sym-497163"></a>

## BodyJointEstimator::BodyJointEstimator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 54 · function

```
BodyJointEstimator::BodyJointEstimator()
```

AST · строки 54–57

```
55 Инициализирует — : m { new Private() }
56 Пустое тело функции.
```

<a id="sym-497164"></a>

## BodyJointEstimator::SurfaceJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 59 · function

```
const std::vector<int> & BodyJointEstimator::SurfaceJoints() const
```

Границы Ctags · строки 59–62

```
61 Возвращает m->surfaceJoints
```

<a id="sym-497165"></a>

## BodyJointEstimator::CoreJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 64 · function

```
const std::vector<int> & BodyJointEstimator::CoreJoints() const
```

Границы Ctags · строки 64–67

```
66 Возвращает m->coreJoints
```

<a id="sym-497166"></a>

## BodyJointEstimator::DependentJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 69 · function

```
const std::vector<int> & BodyJointEstimator::DependentJoints() const
```

Границы Ctags · строки 69–72

```
71 Возвращает m->dependentJoints
```

<a id="sym-497167"></a>

## BodyJointEstimator::VertexJointMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 74 · function

```
const SparseMatrix<float> & BodyJointEstimator::VertexJointMatrix() const
```

Границы Ctags · строки 74–77

```
76 Возвращает m->jvm
```

<a id="sym-497168"></a>

## BodyJointEstimator::JointJointMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 79 · function

```
const SparseMatrix<float> & BodyJointEstimator::JointJointMatrix() const
```

Границы Ctags · строки 79–82

```
81 Возвращает m->jjm
```

<a id="sym-497169"></a>

## BodyJointEstimator::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 84 · function

```
void BodyJointEstimator::Init(const std::string & json)
```

AST · строки 84–88

```
86 Объявляет — auto jointCorrespondence = TITAN_NAMESPACE::ReadJson(json);
87 Вызывает Init(jointCorrespondence)
```

<a id="sym-497170"></a>

## BodyJointEstimator::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 90 · function

```
void BodyJointEstimator::Init(const JsonElement & json)
```

AST · строки 90–135

```
92 Объявляет — std::vector<int> jjR = json["jjR"].Get<std::vector<int>>();
93 Объявляет — std::vector<int> jjC = json["jjC"].Get<std::vector<int>>();
94 Объявляет — std::vector<float> jjV = json["jjV"].Get<std::vector<float>>();
95 Объявляет — int jointCount = json["joint_count"].Get<int>();
96 Объявляет — int vertexCount = json["vertex_count"].Get<int>();
97 Записывает в m->jjm значение SparseMatrix<float>(jointCount, jointCount)
98 Объявляет — std::set<int> dependentJoints;
100 Цикл — for (int i = 0; i < jjR.size(); ++i)
102   Записывает в m->jjm.insert(jjR[i], jjC[i]) значение jjV[i]
103   Если (jjC[i] != jjR[i])
105     Вызывает dependentJoints.insert(jjC[i])
108 Вызывает m->jjm.makeCompressed()
110 Объявляет — std::vector<int> jvR = json["jvR"].Get<std::vector<int>>();
111 Объявляет — std::vector<int> jvC = json["jvC"].Get<std::vector<int>>();
112 Объявляет — std::vector<float> jvV = json["jvV"].Get<std::vector<float>>();
113 Записывает в m->jvm значение SparseMatrix<float>(vertexCount, jointCount)
114 Объявляет — std::set<int> coreJoints;
115 Объявляет — std::set<int> surfaceJoints;
116 Вызывает coreJoints.insert(0)
117 Цикл — for (int i = 0; i < jvR.size(); ++i)
119   Записывает в m->jvm.insert(jvR[i], jvC[i]) значение jvV[i]
120   Если (jvV[i] == 1.0f)
123     Вызывает surfaceJoints.insert(jvC[i])
125   Иначе
128     Вызывает coreJoints.insert(jvC[i])
131 Записывает в m->coreJoints значение { coreJoints.begin(), coreJoints.end() }
132 Записывает в m->dependentJoints значение { dependentJoints.begin(), dependentJoints.end() }
133 Записывает в m->surfaceJoints значение { surfaceJoints.begin(), surfaceJoints.end() }
134 Вызывает m->jvm.makeCompressed()
```

<a id="sym-497171"></a>

## BodyJointEstimator::EstimateJointWorldTranslations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 137 · function

```
Eigen::Matrix<float,3,-1> BodyJointEstimator::EstimateJointWorldTranslations(const Eigen::Ref<const Eigen::Matrix<float,3,-1>> & vertices) const
```

AST · строки 137–140

```
139 Возвращает vertices * m->jvm * m->jjm
```

<a id="sym-497172"></a>

## BodyJointEstimator::FixJointOrients

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 142 · function

```
void BodyJointEstimator::FixJointOrients(const BodyGeometry<float> & archetypeGeometry,std::vector<Eigen::Transform<float,3,Eigen::Affine>> & targetJoints,const Eigen::Matrix3Xf & targetVertices) const
```

AST · строки 142–347

```
145 Объявляет — const auto aimShortestArc = []( const Eigen::Affine3f& T_current, const Eigen::Vector3f& targetPosWorld, bool aimOpposite = false) { constexpr float kEps = 1e-6f; Eigen::Quaternionf qR0(T_current.linear()); if (qR0.squaredNorm() < 1e-12f) return T_current; qR0.normalize(); const Eigen::Matrix3f R0 = qR0.toRotationMatrix(); const Eigen::Vector3f x0 = R0.col(0); const Eigen::Vector3f y0 = R0.col(1); const Eigen::Vector3f z0 = R0.col(2); Eigen::Vector3f b = targetPosWorld - T_current.translation(); if (b.squaredNorm() < kEps) { Eigen::Affine3f out = T_current; out.linear() = R0; return out; } if (aimOpposite) b = -b; b.normalize(); const float dot = std::max(-1.0f, std::min(1.0f, x0.dot(b))); Eigen::Quaternionf qSwing; if (dot > 1.0f - 1e-6f) { qSwing = Eigen::Quaternionf::Identity(); } else if (dot < -1.0f + 1e-6f) { const Eigen::Vector3f axis = x0.unitOrthogonal().normalized(); qSwing = Eigen::AngleAxisf(static_cast<float>(CARBON_PI), axis); } else { qSwing = Eigen::Quaternionf::FromTwoVectors(x0, b); } Eigen::Matrix3f R1 = qSwing.toRotationMatrix() * R0; const Eigen::Vector3f x1 = R1.col(0); Eigen::Vector3f y1 = R1.col(1); Eigen::Vector3f z1 = R1.col(2); Eigen::Vector3f u = y0 - x1 * (x1.dot(y0)); if (u.squaredNorm() < kEps) { u = z0 - x1 * (x1.dot(z0)); } if (u.squaredNorm() < kEps) { Eigen::Affine3f out = T_current; out.linear() = R1; return out; } u.normalize(); const float a0 = y1.dot(u); const float a1 = z1.dot(u); const float theta = std::atan2(a1, a0); Eigen::AngleAxisf twist(theta, x1); Eigen::Matrix3f R_out = twist.toRotationMatrix() * R1; Eigen::Affine3f T_out = T_current; T_out.linear() = R_out; return T_out; };
219 Объявляет — const auto findSpecialChild = [this, &targetVertices, &archetypeGeometry, &targetJoints](int jointIndex) -> std::pair<Eigen::Vector3f, bool> { const auto& jointNames = archetypeGeometry.GetJointNames(); if (jointIndex < 0 || jointIndex >= (int)jointNames.size()) return { {}, false }; const std::unordered_map<std::string, int> joint_vertex_ids = { { "thumb_03_l", 40259 }, { "index_03_l", 39994 }, { "middle_03_l", 39712 }, { "ring_03_l", 40461 }, { "pinky_03_l", 24213 }, { "thumb_03_r", 32698 }, { "index_03_r", 32431 }, { "middle_03_r", 32149 }, { "ring_03_r", 32898 }, { "pinky_03_r", 27999 }, { "bigtoe_02_l", 25947 }, { "indextoe_02_l", 43919 }, { "middletoe_02_l", 26137 }, { "ringtoe_02_l", 24757 }, { "littletoe_02_l", 40604 }, { "bigtoe_02_r", 30419 }, { "indextoe_02_r", 36344 }, { "middletoe_02_r", 30678 }, { "ringtoe_02_r", 28747 }, { "littletoe_02_r", 33041 }, }; const std::unordered_map<std::string, std::vector<std::string>> joint_joints_ids = { { "hand_l", { "middle_metacarpal_l", "ring_metacarpal_l" } }, { "hand_r", { "middle_metacarpal_r", "middle_metacarpal_r" } }, }; //Define aiming positions candidates Eigen::Vector3f targetPosition = { 0.0f, 0.0f, 0.0f }; Eigen::Vector3f archPosition = {0.0f, 0.0f, 0.0f}; auto vertexMapperIt = joint_vertex_ids.find(jointNames[jointIndex]); if (vertexMapperIt != joint_vertex_ids.end()) { targetPosition = targetVertices.col(vertexMapperIt->second); archPosition = archetypeGeometry.GetMesh(0).Vertices().col(vertexMapperIt->second); } auto jointMapperIt = joint_joints_ids.find(jointNames[jointIndex]); if (jointMapperIt != joint_joints_ids.end()) { targetPosition = { 0.0f, 0.0f, 0.0f }; archPosition = { 0.0f, 0.0f, 0.0f }; for (const auto& jointName : jointMapperIt->second) { int aimJointIndex = std::distance(jointNames.begin(), std::find(jointNames.begin(), jointNames.end(), jointName)); targetPosition += targetJoints[aimJointIndex].translation(); archPosition += archetypeGeometry.GetBindMatrices()[aimJointIndex].translation(); } targetPosition /= jointMapperIt->second.size(); archPosition /= jointMapperIt->second.size(); } const auto& archJoint = archetypeGeometry.GetBindMatrices()[jointIndex]; Eigen::Vector3f p = archJoint.translation(); Eigen::Vector3f aim = (archJoint.linear() * Eigen::Vector3f::UnitX()).normalized(); float bestScore = -std::numeric_limits<float>::infinity(); float bestSigned = 0.0f; Eigen::Vector3f d = archPosition - p; float n = d.norm(); if (n > 1e-6f) { d /= n; float signedDot = aim.dot(d); float score = std::abs(signedDot); bestScore = score; bestSigned = signedDot; } else { targetPosition = {0.0f, 0.0f, 0.0f}; } if (targetPosition.squaredNorm() == 0.0f) { const auto& jointHierarchy = archetypeGeometry.GetJointParentIndices(); for (int i = 0; i < (int)jointHierarchy.size(); ++i) { if (jointHierarchy[i] != jointIndex) continue; if (std::find(CoreJoints().begin(), CoreJoints().end(), i) == CoreJoints().end()) { continue; } d = archetypeGeometry.GetBindMatrices()[i].translation() - p; n = d.norm(); if (n < 1e-6f) continue; d /= n; float signedDot = aim.dot(d); float score = std::abs(signedDot); if (score > bestScore && score > 0.9397) { bestScore = score; bestSigned = signedDot; targetPosition = targetJoints[i].translation(); } } } return { targetPosition, bestSigned < 0.0f }; };
327 Перебор — for (int ji : CoreJoints())
329   Если (ji == 0)
331     Переходит к следующей итерации — continue;
334   Объявляет — auto [aimingPosition, aimOpposite] = findSpecialChild(ji);
335   Если (aimingPosition.squaredNorm() == 0.0f)
337     Переходит к следующей итерации — continue;
339   Записывает в targetJoints[ji] значение aimShortestArc(targetJoints[ji], aimingPosition, aimOpposite)
341 Объявляет — const auto& jointHierarchy = archetypeGeometry.GetJointParentIndices();
342 Перебор — for (int ji : DependentJoints())
344   Объявляет — int parentIndex = jointHierarchy[ji];
345   Записывает в targetJoints[ji].linear() значение targetJoints[parentIndex].linear()
```

<a id="sym-497173"></a>

## BodyJointEstimator::FixJointOrients::__anon96966c1c0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 149 · function

```
BodyJointEstimator::FixJointOrients::__anon96966c1c0102( const Eigen::Affine3f& T_current, const Eigen::Vector3f& targetPosWorld, bool aimOpposite = false)
```

Лямбда AST · строки 149–217

```
145 Захват лямбды — []
150 Объявляет — constexpr float kEps = 1e-6f;
152 Объявляет — Eigen::Quaternionf qR0(T_current.linear());
153 Если (qR0.squaredNorm() < 1e-12f)
154   Возвращает T_current
155 Вызывает qR0.normalize()
156 Объявляет — const Eigen::Matrix3f R0 = qR0.toRotationMatrix();
157 Объявляет — const Eigen::Vector3f x0 = R0.col(0);
158 Объявляет — const Eigen::Vector3f y0 = R0.col(1);
159 Объявляет — const Eigen::Vector3f z0 = R0.col(2);
161 Объявляет — Eigen::Vector3f b = targetPosWorld - T_current.translation();
162 Если (b.squaredNorm() < kEps)
164   Объявляет — Eigen::Affine3f out = T_current;
165   Записывает в out.linear() значение R0
166   Возвращает out
168 Если (aimOpposite)
169   Записывает в b значение -b
170 Вызывает b.normalize()
172 Объявляет — const float dot = std::max(-1.0f, std::min(1.0f, x0.dot(b)));
173 Объявляет — Eigen::Quaternionf qSwing;
174 Если (dot > 1.0f - 1e-6f)
176   Записывает в qSwing значение Eigen::Quaternionf::Identity()
178 Иначе
178   Если (dot < -1.0f + 1e-6f)
180     Объявляет — const Eigen::Vector3f axis = x0.unitOrthogonal().normalized();
181     Записывает в qSwing значение Eigen::AngleAxisf(static_cast<float>(CARBON_PI), axis)
183   Иначе
185     Записывает в qSwing значение Eigen::Quaternionf::FromTwoVectors(x0, b)
188 Объявляет — Eigen::Matrix3f R1 = qSwing.toRotationMatrix() * R0;
190 Объявляет — const Eigen::Vector3f x1 = R1.col(0);
191 Объявляет — Eigen::Vector3f y1 = R1.col(1);
192 Объявляет — Eigen::Vector3f z1 = R1.col(2);
194 Объявляет — Eigen::Vector3f u = y0 - x1 * (x1.dot(y0));
195 Если (u.squaredNorm() < kEps)
197   Записывает в u значение z0 - x1 * (x1.dot(z0))
199 Если (u.squaredNorm() < kEps)
201   Объявляет — Eigen::Affine3f out = T_current;
202   Записывает в out.linear() значение R1
203   Возвращает out
205 Вызывает u.normalize()
207 Объявляет — const float a0 = y1.dot(u);
208 Объявляет — const float a1 = z1.dot(u);
209 Объявляет — const float theta = std::atan2(a1, a0);
211 Объявляет — Eigen::AngleAxisf twist(theta, x1);
212 Объявляет — Eigen::Matrix3f R_out = twist.toRotationMatrix() * R1;
214 Объявляет — Eigen::Affine3f T_out = T_current;
215 Записывает в T_out.linear() значение R_out
216 Возвращает T_out
```

<a id="sym-497174"></a>

## BodyJointEstimator::FixJointOrients::__anon96966c1c0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyJointEstimator.cpp, строка 220 · function

```
std::pair<Eigen::Vector3f,bool> BodyJointEstimator::FixJointOrients::__anon96966c1c0202(int jointIndex)
```

Лямбда AST · строки 220–325

```
219 Захват лямбды — [this, &targetVertices, &archetypeGeometry, &targetJoints]
221 Объявляет — const auto& jointNames = archetypeGeometry.GetJointNames();
222 Если (jointIndex < 0 || jointIndex >= (int)jointNames.size())
223   Возвращает { {}, false }
225 Объявляет — const std::unordered_map<std::string, int> joint_vertex_ids = { { "thumb_03_l", 40259 }, { "index_03_l", 39994 }, { "middle_03_l", 39712 }, { "ring_03_l", 40461 }, { "pinky_03_l", 24213 }, { "thumb_03_r", 32698 }, { "index_03_r", 32431 }, { "middle_03_r", 32149 }, { "ring_03_r", 32898 }, { "pinky_03_r", 27999 }, { "bigtoe_02_l", 25947 }, { "indextoe_02_l", 43919 }, { "middletoe_02_l", 26137 }, { "ringtoe_02_l", 24757 }, { "littletoe_02_l", 40604 }, { "bigtoe_02_r", 30419 }, { "indextoe_02_r", 36344 }, { "middletoe_02_r", 30678 }, { "ringtoe_02_r", 28747 }, { "littletoe_02_r", 33041 }, };
247 Объявляет — const std::unordered_map<std::string, std::vector<std::string>> joint_joints_ids = { { "hand_l", { "middle_metacarpal_l", "ring_metacarpal_l" } }, { "hand_r", { "middle_metacarpal_r", "middle_metacarpal_r" } }, };
252 Объявляет — Eigen::Vector3f targetPosition = { 0.0f, 0.0f, 0.0f };
253 Объявляет — Eigen::Vector3f archPosition = {0.0f, 0.0f, 0.0f};
254 Объявляет — auto vertexMapperIt = joint_vertex_ids.find(jointNames[jointIndex]);
255 Если (vertexMapperIt != joint_vertex_ids.end())
257   Записывает в targetPosition значение targetVertices.col(vertexMapperIt->second)
258   Записывает в archPosition значение archetypeGeometry.GetMesh(0).Vertices().col(vertexMapperIt->second)
261 Объявляет — auto jointMapperIt = joint_joints_ids.find(jointNames[jointIndex]);
262 Если (jointMapperIt != joint_joints_ids.end())
264   Записывает в targetPosition значение { 0.0f, 0.0f, 0.0f }
265   Записывает в archPosition значение { 0.0f, 0.0f, 0.0f }
266   Перебор — for (const auto& jointName : jointMapperIt->second)
268     Объявляет — int aimJointIndex = std::distance(jointNames.begin(), std::find(jointNames.begin(), jointNames.end(), jointName));
269     Обновляет targetPosition операцией += с targetJoints[aimJointIndex].translation()
270     Обновляет archPosition операцией += с archetypeGeometry.GetBindMatrices()[aimJointIndex].translation()
272   Обновляет targetPosition операцией /= с jointMapperIt->second.size()
273   Обновляет archPosition операцией /= с jointMapperIt->second.size()
276 Объявляет — const auto& archJoint = archetypeGeometry.GetBindMatrices()[jointIndex];
277 Объявляет — Eigen::Vector3f p = archJoint.translation();
278 Объявляет — Eigen::Vector3f aim = (archJoint.linear() * Eigen::Vector3f::UnitX()).normalized();
279 Объявляет — float bestScore = -std::numeric_limits<float>::infinity();
280 Объявляет — float bestSigned = 0.0f;
282 Объявляет — Eigen::Vector3f d = archPosition - p;
283 Объявляет — float n = d.norm();
284 Если (n > 1e-6f)
286   Обновляет d операцией /= с n
287   Объявляет — float signedDot = aim.dot(d);
288   Объявляет — float score = std::abs(signedDot);
289   Записывает в bestScore значение score
290   Записывает в bestSigned значение signedDot
291 Иначе
293   Записывает в targetPosition значение {0.0f, 0.0f, 0.0f}
297 Если (targetPosition.squaredNorm() == 0.0f)
299   Объявляет — const auto& jointHierarchy = archetypeGeometry.GetJointParentIndices();
300   Цикл — for (int i = 0; i < (int)jointHierarchy.size(); ++i)
302     Если (jointHierarchy[i] != jointIndex)
303       Переходит к следующей итерации — continue;
304     Если (std::find(CoreJoints().begin(), CoreJoints().end(), i) == CoreJoints().end())
306       Переходит к следующей итерации — continue;
308     Записывает в d значение archetypeGeometry.GetBindMatrices()[i].translation() - p
309     Записывает в n значение d.norm()
310     Если (n < 1e-6f)
311       Переходит к следующей итерации — continue;
312     Обновляет d операцией /= с n
313     Объявляет — float signedDot = aim.dot(d);
314     Объявляет — float score = std::abs(signedDot);
315     Если (score > bestScore && score > 0.9397)
317       Записывает в bestScore значение score
318       Записывает в bestSigned значение signedDot
319       Записывает в targetPosition значение targetJoints[i].translation()
324 Возвращает { targetPosition, bestSigned < 0.0f }
```

<a id="sym-497175"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurement.cpp, строка 17 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 17–27

```
21 Объявляет — BodyMeasurement bodyMeasurement;
22 Записывает в bodyMeasurement.m_type значение Semantic
23 Записывает в bodyMeasurement.m_name значение name
24 Записывает в bodyMeasurement.m_weights значение weights
25 Записывает в bodyMeasurement.m_normal значение { 0.0f, 0.0f, 0.0f }
26 Возвращает bodyMeasurement
```

<a id="sym-497176"></a>

## BodyMeasurement::FromJSON

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurement.cpp, строка 29 · function

```
std::vector<BodyMeasurement> BodyMeasurement::FromJSON(const JsonElement & json,const Eigen::Matrix3Xf & baseVertices)
```

AST · строки 29–161

```
31 Объявляет — std::vector<BodyMeasurement> measurements;
32 Объявляет — std::vector<std::string> possibleMeasurementKeys = {"contours", "measurements"};
33 Объявляет — std::string measurementKey;
34 Объявляет — const int numVertices = (int)baseVertices.cols();
36 Перебор — for (const auto& key : possibleMeasurementKeys)
38   Если (json.Contains(key) && json[key].IsArray())
40     Записывает в measurementKey значение key
44 Если (!measurementKey.empty())
46   Перебор — for (const auto& item : json[measurementKey].Array())
48     Если (!item.Contains("type"))
50       Вызывает CARBON_CRITICAL("Invalid json file. Missing \"type\" key in one or more element.")
53     Если (!item.Contains("name"))
55       Вызывает CARBON_CRITICAL("Invalid json file. Missing \"name\" key in one or more element.")
58     Объявляет — BodyMeasurement result;
60     Объявляет — const std::string type = item["type"].Get<std::string>();
61     Если (type == "Circumference")
63       Записывает в result.m_type значение BodyMeasurement::Circumference
65     Иначе
65       Если (type == "Axis")
67         Записывает в result.m_type значение BodyMeasurement::Axis
69       Иначе
69         Если (type == "SampledLine")
71           Записывает в result.m_type значение BodyMeasurement::SampledLine
73         Иначе
73           Если (type == "IndexedLine")
75             Записывает в result.m_type значение BodyMeasurement::IndexedLine
77           Иначе
77             Если (type == "Semantic")
79               Записывает в result.m_type значение BodyMeasurement::Semantic
81             Иначе
83               Вызывает CARBON_CRITICAL("Invalid json file. Unknown \"type\" key in one or more element.")
88     Записывает в result.m_name значение GetAlias(item["name"].Get<std::string>())
89     Если (result.m_type != BodyMeasurement::Semantic)
91       Записывает в result.m_vertexIDs значение item["vertex"].Get<std::vector<int>>()
92       Если (result.m_type == BodyMeasurement::Axis && result.m_vertexIDs.size() != 2)
94         Вызывает CARBON_CRITICAL("axis measurement {} needs to contain two vertices", result.m_name)
96       Цикл — for (int i = 0; i < (int)result.m_vertexIDs.size(); ++i)
98         Если (result.m_vertexIDs[i] >= numVertices)
100           Вызывает CARBON_CRITICAL("invalid vertex id for measurement {} ({}): {} ({} of {})", result.m_name, type, result.m_vertexIDs[i], i, result.m_vertexIDs.size())
102         Если (result.m_vertexIDs[i] < 0)
104           Если (result.m_type == BodyMeasurement::Axis)
106             Если (i == 0)
108               Объявляет — int lowPointIndex{};
109               Вызывает baseVertices.row(1).minCoeff(&lowPointIndex)
110               Записывает в result.m_vertexIDs[i] значение lowPointIndex
112             Иначе
114               Объявляет — int highPointIndex{};
115               Вызывает baseVertices.row(1).maxCoeff(&highPointIndex)
116               Записывает в result.m_vertexIDs[i] значение highPointIndex
119           Иначе
121             Вызывает CARBON_CRITICAL("invalid vertex id for measurement {} ({}): {} ({} of {})", result.m_name, type, result.m_vertexIDs[i], i, result.m_vertexIDs.size())
126     Иначе
128       Объявляет — const std::vector<float> weights = item["weights"].Get<std::vector<float>>();
129       Записывает в result.m_weights значение Eigen::Map<const Eigen::VectorXf>(weights.data(), weights.size())
131     Объявляет — std::vector<float> normal{ 0.0f, 0.0f, 0.0f };
132     Если (item.Contains("normal") && item["normal"].IsArray())
134       Записывает в normal значение item["normal"].Get<std::vector<float>>()
136     Записывает в result.m_normal значение { normal[0], normal[1], normal[2] }
137     Записывает в result.m_numVertices значение numVertices
138     Если (item.Contains("minInputValue"))
140       Записывает в result.minInputValue значение item["minInputValue"].Value<float>()
142     Если (item.Contains("minVariableInputRange") && item["minVariableInputRange"].Contains("lower") && item["minVariableInputRange"].Contains("upper"))
144       Записывает в result.variableMinInputValues.first значение item["minVariableInputRange"]["lower"].Value<float>()
145       Записывает в result.variableMinInputValues.second значение item["minVariableInputRange"]["upper"].Value<float>()
147     Если (item.Contains("maxInputValue"))
149       Записывает в result.maxInputValue значение item["maxInputValue"].Value<float>()
151     Если (item.Contains("maxVariableInputRange") && item["maxVariableInputRange"].Contains("lower") && item["maxVariableInputRange"].Contains("upper"))
153       Записывает в result.variableMaxInputValues.first значение item["maxVariableInputRange"]["lower"].Value<float>()
154       Записывает в result.variableMaxInputValues.second значение item["maxVariableInputRange"]["upper"].Value<float>()
157     Вызывает measurements.emplace_back(result)
160 Возвращает measurements
```

<a id="sym-497177"></a>

## BodyMeasurement::GetBodyMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurement.cpp, строка 163 · function

```
Eigen::VectorXf BodyMeasurement::GetBodyMeasurements(const std::vector<BodyMeasurement> & measurements,const Eigen::Matrix<float,3,-1> & mesh,const Eigen::VectorXf & RawControls)
```

AST · строки 163–199

```
167 Объявляет — Eigen::VectorXf result = Eigen::VectorXf::Zero(measurements.size());
169 Цикл — for (size_t i = 0; i < measurements.size(); i++)
171   Если ((measurements[i].m_type != Semantic) && (measurements[i].m_numVertices != (int)mesh.cols()))
173     Вызывает CARBON_CRITICAL("mesh does not match measurements")
176   Объявляет — const auto& measurement = measurements[i];
177   Если (measurement.m_type == BodyMeasurement::Axis)
180     Объявляет — const float lowPoint = mesh(1, measurement.m_vertexIDs[0]);
181     Объявляет — const float highPoint = mesh(1, measurement.m_vertexIDs[1]);
182     Записывает в result[i] значение highPoint - lowPoint
185   Иначе
185     Если (measurement.m_type == BodyMeasurement::Semantic)
187       Вызывает CARBON_ASSERT(RawControls.size() >= measurement.m_weights.size(), "measurement.cpp semantic constraint has more weights then raw controls: {} vs {}", RawControls.size(), measurement.m_weights.size())
188       Записывает в result[i] значение RawControls.head(measurement.m_weights.size()).dot(measurement.m_weights)
190     Иначе
192       Цикл — for (int j = 0; j < static_cast<int>(measurement.m_barycentricCoordinates.size()) - 1; j++)
194         Обновляет result[i] операцией += с (measurement.m_barycentricCoordinates[j + 1].Evaluate<3>(mesh) - measurement.m_barycentricCoordinates[j].Evaluate<3>(mesh)).norm()
198 Возвращает result
```

<a id="sym-497178"></a>

## BodyMeasurement::GetMeasurementDebugPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurement.cpp, строка 201 · function

```
Eigen::Matrix3Xf BodyMeasurement::GetMeasurementDebugPoints(const Eigen::Matrix3Xf & vertices) const
```

AST · строки 201–205

```
203 Операция — (void)vertices
204 Возвращает Eigen::Map<const Eigen::Matrix3Xf>((const float*)m_debugPoints.data(), 3, (int)m_debugPoints.size())
```

<a id="sym-497179"></a>

## BodyMeasurement::UpdateBodyMeasurementPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurement.cpp, строка 207 · function

```
void BodyMeasurement::UpdateBodyMeasurementPoints(std::vector<BodyMeasurement> & measurements,const Eigen::Matrix<float,3,-1> & vertices,const Eigen::Matrix<float,3,-1> & vertexNormals,const HalfEdgeMesh<float> & heTopology,TaskThreadPool * threadPool,bool debug)
```

AST · строки 207–310

```
214 Объявляет — int count = 0;
215 Объявляет — auto updateMeasurements = [&](int start, int end) { for (int ci = start; ci < end; ++ci) { auto& measurement = measurements[ci]; const auto previousBarycentricCoordinates = measurement.m_barycentricCoordinates; measurement.m_barycentricCoordinates.clear(); measurement.m_barycentricCoordinates.reserve(measurement.m_vertexIDs.size()); if (measurement.m_type == BodyMeasurement::Circumference) { // circumference constraint const Eigen::Vector3f& pointOnPlane = vertices.col(measurement.m_vertexIDs[0]); for (int j = 0; j < (int)measurement.m_vertexIDs.size(); j++) { Eigen::Vector3f res = vertices.col(measurement.m_vertexIDs[j]); float d = (res - pointOnPlane).dot(measurement.m_normal); res = res - d * measurement.m_normal; Eigen::Vector3f offsetDirection = (-1.0f) * (vertexNormals.col(measurement.m_vertexIDs[j]) - (vertexNormals.col(measurement.m_vertexIDs[j]).dot(measurement.m_normal) * measurement.m_normal)); count++; const auto& closestFaceCoord = ClosestMeshCoordToLine(heTopology, vertices, measurement.m_vertexIDs[j], res, offsetDirection); measurement.m_barycentricCoordinates.push_back(closestFaceCoord.bc); } // close the loop if (!measurement.m_barycentricCoordinates.empty()) { measurement.m_barycentricCoordinates.push_back(measurement.m_barycentricCoordinates.front()); } } else if (measurement.m_type == BodyMeasurement::IndexedLine) { // it's a non sampling constraint
                for (size_t i = 0; i < measurement.m_vertexIDs.size(); i++)
                {
                    // TODO bake this we don't need to add em every time measurement.m_barycentricCoordinates.push_back(BarycentricCoordinates<float>({ measurement.m_vertexIDs[i], measurement.m_vertexIDs[i], measurement.m_vertexIDs[i] }, { 1, 0, 0 })); } } else if (measurement.m_type == BodyMeasurement::SampledLine) { measurement.m_debugPoints.clear(); const int numSegments = 16; const int raysPerSection = numSegments / (static_cast<int>(measurement.m_vertexIDs.size()) - 1); int startIdx = measurement.m_vertexIDs[0]; measurement.m_barycentricCoordinates.reserve(raysPerSection * (static_cast<int>(measurement.m_vertexIDs.size()) - 1)); const Eigen::Vector3f direction = (vertices.col(measurement.m_vertexIDs.back()) - vertices.col(measurement.m_vertexIDs.front())).normalized(); Eigen::Vector3f offsetDirection; if (measurement.m_normal.squaredNorm() > 0) { offsetDirection = measurement.m_normal.normalized(); } else { const Eigen::Vector3f n0 = vertexNormals.col(measurement.m_vertexIDs.front()); const Eigen::Vector3f n1 = vertexNormals.col(measurement.m_vertexIDs.back()); offsetDirection = (n0 + n1).normalized(); } for (size_t i = 1; i < measurement.m_vertexIDs.size(); i++) { const Eigen::Vector3f& o1 = vertices.col(measurement.m_vertexIDs[i - 1]); const Eigen::Vector3f& o2 = vertices.col(measurement.m_vertexIDs[i]); for (int j = 0; j < raysPerSection; j++) { const float t = (float)j / (float)(raysPerSection - 1); const Eigen::Vector3f origin = o1 + t * (o2 - o1); BCoordExt closestFaceCoord = ClosestMeshCoordToLine(heTopology, vertices, startIdx, origin, offsetDirection); if (debug) { Eigen::Vector3f pos = closestFaceCoord.bc.Evaluate<3>(vertices); Eigen::Vector3f newPos = origin + (pos - origin).dot(offsetDirection) * offsetDirection; measurement.m_debugPoints.push_back(origin); measurement.m_debugPoints.push_back(newPos); } startIdx = closestFaceCoord.bc.Index(0); measurement.m_barycentricCoordinates.push_back(closestFaceCoord.bc); count++; } } } measurement.UpdateVisualizationMeasurementPoints(vertices, 5); } };
307 Если (threadPool)
307   Вызывает threadPool->AddTaskRangeAndWait((int)measurements.size(), updateMeasurements)
308 Иначе
308   Вызывает updateMeasurements(0, (int)measurements.size())
```

<a id="sym-497180"></a>

## BodyMeasurement::UpdateBodyMeasurementPoints::__anon3e5c40060102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurement.cpp, строка 215 · function

```
BodyMeasurement::UpdateBodyMeasurementPoints::__anon3e5c40060102(int start, int end)
```

Лямбда AST · строки 215–306

```
215 Захват лямбды — [&]
216 Цикл — for (int ci = start; ci < end; ++ci)
218   Объявляет — auto& measurement = measurements[ci];
219   Объявляет — const auto previousBarycentricCoordinates = measurement.m_barycentricCoordinates;
220   Вызывает measurement.m_barycentricCoordinates.clear()
222   Вызывает measurement.m_barycentricCoordinates.reserve(measurement.m_vertexIDs.size())
223   Если (measurement.m_type == BodyMeasurement::Circumference)
226     Объявляет — const Eigen::Vector3f& pointOnPlane = vertices.col(measurement.m_vertexIDs[0]);
228     Цикл — for (int j = 0; j < (int)measurement.m_vertexIDs.size(); j++)
230       Объявляет — Eigen::Vector3f res = vertices.col(measurement.m_vertexIDs[j]);
231       Объявляет — float d = (res - pointOnPlane).dot(measurement.m_normal);
232       Записывает в res значение res - d * measurement.m_normal
234       Объявляет — Eigen::Vector3f offsetDirection = (-1.0f) * (vertexNormals.col(measurement.m_vertexIDs[j]) - (vertexNormals.col(measurement.m_vertexIDs[j]).dot(measurement.m_normal) * measurement.m_normal));
236       Операция — count++
237       Объявляет — const auto& closestFaceCoord = ClosestMeshCoordToLine(heTopology, vertices, measurement.m_vertexIDs[j], res, offsetDirection);
238       Вызывает measurement.m_barycentricCoordinates.push_back(closestFaceCoord.bc)
242     Если (!measurement.m_barycentricCoordinates.empty())
244       Вызывает measurement.m_barycentricCoordinates.push_back(measurement.m_barycentricCoordinates.front())
247   Иначе
247     Если (measurement.m_type == BodyMeasurement::IndexedLine)
250       Цикл — for (size_t i = 0; i < measurement.m_vertexIDs.size(); i++)
253         Вызывает measurement.m_barycentricCoordinates.push_back(BarycentricCoordinates<float>({ measurement.m_vertexIDs[i], measurement.m_vertexIDs[i], measurement.m_vertexIDs[i] }, { 1, 0, 0 }))
258     Иначе
258       Если (measurement.m_type == BodyMeasurement::SampledLine)
260         Вызывает measurement.m_debugPoints.clear()
261         Объявляет — const int numSegments = 16;
262         Объявляет — const int raysPerSection = numSegments / (static_cast<int>(measurement.m_vertexIDs.size()) - 1);
263         Объявляет — int startIdx = measurement.m_vertexIDs[0];
264         Вызывает measurement.m_barycentricCoordinates.reserve(raysPerSection * (static_cast<int>(measurement.m_vertexIDs.size()) - 1))
266         Объявляет — const Eigen::Vector3f direction = (vertices.col(measurement.m_vertexIDs.back()) - vertices.col(measurement.m_vertexIDs.front())).normalized();
267         Объявляет — Eigen::Vector3f offsetDirection;
268         Если (measurement.m_normal.squaredNorm() > 0)
270           Записывает в offsetDirection значение measurement.m_normal.normalized()
272         Иначе
274           Объявляет — const Eigen::Vector3f n0 = vertexNormals.col(measurement.m_vertexIDs.front());
275           Объявляет — const Eigen::Vector3f n1 = vertexNormals.col(measurement.m_vertexIDs.back());
276           Записывает в offsetDirection значение (n0 + n1).normalized()
279         Цикл — for (size_t i = 1; i < measurement.m_vertexIDs.size(); i++)
281           Объявляет — const Eigen::Vector3f& o1 = vertices.col(measurement.m_vertexIDs[i - 1]);
282           Объявляет — const Eigen::Vector3f& o2 = vertices.col(measurement.m_vertexIDs[i]);
283           Цикл — for (int j = 0; j < raysPerSection; j++)
285             Объявляет — const float t = (float)j / (float)(raysPerSection - 1);
286             Объявляет — const Eigen::Vector3f origin = o1 + t * (o2 - o1);
288             Объявляет — BCoordExt closestFaceCoord = ClosestMeshCoordToLine(heTopology, vertices, startIdx, origin, offsetDirection);
290             Если (debug)
292               Объявляет — Eigen::Vector3f pos = closestFaceCoord.bc.Evaluate<3>(vertices);
293               Объявляет — Eigen::Vector3f newPos = origin + (pos - origin).dot(offsetDirection) * offsetDirection;
294               Вызывает measurement.m_debugPoints.push_back(origin)
295               Вызывает measurement.m_debugPoints.push_back(newPos)
298             Записывает в startIdx значение closestFaceCoord.bc.Index(0)
299             Вызывает measurement.m_barycentricCoordinates.push_back(closestFaceCoord.bc)
300             Операция — count++
304   Вызывает measurement.UpdateVisualizationMeasurementPoints(vertices, 5)
```

<a id="sym-497181"></a>

## BodyMeasurement::UpdateVisualizationMeasurementPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurement.cpp, строка 312 · function

```
void BodyMeasurement::UpdateVisualizationMeasurementPoints(const Eigen::Matrix3Xf & vertices,int resampling)
```

AST · строки 312–352

```
314 Объявляет — Eigen::Matrix3Xf measurementPoints;
316 Если (GetType() == BodyMeasurement::Axis)
318   Записывает в measurementPoints значение Eigen::Matrix3Xf::Zero(3, 2)
319   Записывает в measurementPoints(1, 0) значение vertices(1, m_vertexIDs[0])
320   Записывает в measurementPoints(1, 1) значение vertices(1, m_vertexIDs[1])
322 Иначе
324   Вызывает measurementPoints.resize(3, m_barycentricCoordinates.size())
325   Цикл — for (size_t j = 0; j < m_barycentricCoordinates.size(); j++)
327     Записывает в measurementPoints.col(j) значение m_barycentricCoordinates[j].Evaluate<3>(vertices)
330   Если (GetType() == BodyMeasurement::Circumference && resampling > 0)
332     Вызывает measurementPoints.conservativeResize(Eigen::NoChange, measurementPoints.cols() - 1)
333     Объявляет — const Eigen::Vector3f& pointOnPlane = vertices.col(m_vertexIDs[0]);
334     Объявляет — auto projectToPlane = [&](const Eigen::Vector3f& point) { Eigen::Vector3f n = m_normal; float d = (point - pointOnPlane).dot(n); // .eval() materialises the result; without it the returned Eigen expression // holds a reference to local `n` (stack-use-after-scope, ASan-flagged). return (point - d * n).eval(); };
342     Объявляет — Eigen::Matrix3Xf resampledPoints = CatmullRom<float, 3>(measurementPoints, resampling, true).SampledPoints().ControlPoints();
343     Цикл — for (int i = 0; i < (int)resampledPoints.cols(); ++i)
345       Записывает в resampledPoints.col(i) значение projectToPlane(resampledPoints.col(i))
347     Записывает в measurementPoints значение resampledPoints
351 Записывает в m_points значение measurementPoints
```

<a id="sym-497182"></a>

## BodyMeasurement::UpdateVisualizationMeasurementPoints::__anon3e5c40060202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurement.cpp, строка 334 · function

```
BodyMeasurement::UpdateVisualizationMeasurementPoints::__anon3e5c40060202(const Eigen::Vector3f& point)
```

Лямбда AST · строки 334–340

```
334 Захват лямбды — [&]
335 Объявляет — Eigen::Vector3f n = m_normal;
336 Объявляет — float d = (point - pointOnPlane).dot(n);
339 Возвращает (point - d * n).eval()
```

<a id="sym-497183"></a>

## BodyMeasurement::GetMeasurementPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurement.cpp, строка 354 · function

```
Eigen::Matrix3Xf BodyMeasurement::GetMeasurementPoints() const
```

AST · строки 354–357

```
356 Возвращает m_points
```

<a id="sym-497184"></a>

## BCoordExt::IsValid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurementHelper.h, строка 26 · function

```
bool BCoordExt::IsValid() const
```

Результат определяет оператор != для левого операнда type и правого операнда BarycentricCoordinatesType::Invalid.

AST · строки 26–26

```
26 Возвращает type != BarycentricCoordinatesType::Invalid
```

<a id="sym-497185"></a>

## BCoordExt::IsVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurementHelper.h, строка 27 · function

```
bool BCoordExt::IsVertex() const
```

Результат определяет оператор == для левого операнда type и правого операнда BarycentricCoordinatesType::Vertex.

AST · строки 27–27

```
27 Возвращает type == BarycentricCoordinatesType::Vertex
```

<a id="sym-497186"></a>

## BCoordExt::IsEdge

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurementHelper.h, строка 28 · function

```
bool BCoordExt::IsEdge() const
```

Результат определяет оператор == для левого операнда type и правого операнда BarycentricCoordinatesType::Edge.

AST · строки 28–28

```
28 Возвращает type == BarycentricCoordinatesType::Edge
```

<a id="sym-497187"></a>

## BCoordExt::IsFace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurementHelper.h, строка 29 · function

```
bool BCoordExt::IsFace() const
```

Результат определяет оператор == для левого операнда type и правого операнда BarycentricCoordinatesType::Face.

AST · строки 29–29

```
29 Возвращает type == BarycentricCoordinatesType::Face
```

<a id="sym-497188"></a>

## PointToLineDistanceSquared

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurementHelper.h, строка 33 · function

```
float PointToLineDistanceSquared(const Eigen::Vector3f & query,const Eigen::Vector3f & origin,const Eigen::Vector3f & direction)
```

AST · строки 33–37

```
35 Объявляет — Eigen::Vector3f linePos = origin + (query - origin).dot(direction) * direction;
36 Возвращает (query - linePos).squaredNorm()
```

<a id="sym-497189"></a>

## PointToSegmentSquared

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurementHelper.h, строка 40 · function

```
std::pair<float,float> PointToSegmentSquared(const Eigen::Vector3f & query,const Eigen::Vector3f & a,const Eigen::Vector3f & b)
```

AST · строки 40–53

```
42 Объявляет — float l = (b - a).squaredNorm();
43 Если (l > 0)
45   Объявляет — float t = std::clamp<float>((query - a).dot(b - a) / l, 0, 1.0f);
46   Объявляет — Eigen::Vector3f pos = (1.0f - t) * a + t * b;
47   Возвращает { t, (query - pos).squaredNorm() }
49 Иначе
51   Возвращает { 0.0f, (query - a).squaredNorm() }
```

<a id="sym-497190"></a>

## SegmentToLineDistanceSquared

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurementHelper.h, строка 56 · function

```
std::pair<float,float> SegmentToLineDistanceSquared(const Eigen::Vector3f & a,const Eigen::Vector3f & b,const Eigen::Vector3f & origin,const Eigen::Vector3f & direction)
```

AST · строки 56–70

```
58 Объявляет — Eigen::Vector3f delta = b - a;
59 Если (delta.squaredNorm() < 1e-16f)
61   Возвращает { 0.5f, PointToLineDistanceSquared(0.5f * (a + b), origin, direction) }
63 Объявляет — Eigen::Vector3f n = delta.cross(direction);
64 Объявляет — Eigen::Vector3f n2 = direction.cross(n);
65 Объявляет — Eigen::Vector3f c1 = a + (origin - a).dot(n2) / (delta.dot(n2)) / delta.norm() * delta;
66 Объявляет — float t = (c1 - a).dot(delta) / delta.norm();
67 Записывает в t значение std::clamp(t, 0.0f, 1.0f)
68 Объявляет — Eigen::Vector3f pos = a + delta * t;
69 Возвращает { t, PointToLineDistanceSquared(pos, origin, direction) }
```

<a id="sym-497191"></a>

## ClosestPointOnTriangle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurementHelper.h, строка 73 · function

```
Eigen::Vector3f ClosestPointOnTriangle(const Eigen::Vector3f & p,const Eigen::Vector3f & a,const Eigen::Vector3f & b,const Eigen::Vector3f & c)
```

AST · строки 73–93

```
75 Объявляет — Eigen::Vector3f e0 = b - a;
76 Объявляет — Eigen::Vector3f e1 = c - a;
77 Объявляет — Eigen::Vector3f normal = e0.cross(e1);
78 Если (normal.squaredNorm() < 1e-16f)
80   Возвращает {0.33334f, 0.33333f, 0.33333f}
82 Иначе
84   Объявляет — Eigen::Vector3f d = p - a;
85   Объявляет — Eigen::Vector3f bary;
86   Записывает в bary[2] значение (e0.cross(d).dot(normal)) / normal.squaredNorm()
87   Записывает в bary[1] значение (d.cross(e1).dot(normal)) / normal.squaredNorm()
88   Записывает в bary[0] значение 1.0f - bary[1] - bary[2]
89   Записывает в bary значение bary.array().min(Eigen::Array3f::Ones()).max(Eigen::Array3f::Zero())
90   Обновляет bary операцией /= с bary.sum()
91   Возвращает bary
```

<a id="sym-497192"></a>

## IntersectLineAndTriangle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurementHelper.h, строка 100 · function

```
std::pair<bool,Eigen::Vector3f> IntersectLineAndTriangle(const Eigen::Vector3f & origin,const Eigen::Vector3f & direction,const Eigen::Vector3f & a,const Eigen::Vector3f & b,const Eigen::Vector3f & c)
```

AST · строки 100–127

```
102 Объявляет — Eigen::Vector3f e0 = b - a;
103 Объявляет — Eigen::Vector3f e1 = c - a;
104 Объявляет — Eigen::Vector3f triangleNormal = e0.cross(e1);
105 Если (triangleNormal.squaredNorm() < 1e-16f)
107   Возвращает {false, {0.33334f, 0.33333f, 0.33333f}}
110 Объявляет — float denom = triangleNormal.dot(direction);
111 Если (denom < 1e-16f)
113   Возвращает {false, {0.33334f, 0.33333f, 0.33333f}}
115 Объявляет — float t = (a - origin).dot(triangleNormal) / denom;
116 Объявляет — Eigen::Vector3f p = origin + t * direction;
118 Объявляет — Eigen::Vector3f d = p - a;
119 Объявляет — Eigen::Vector3f bary;
120 Записывает в bary[2] значение (e0.cross(d).dot(triangleNormal)) / triangleNormal.squaredNorm()
121 Записывает в bary[1] значение (d.cross(e1).dot(triangleNormal)) / triangleNormal.squaredNorm()
122 Записывает в bary[0] значение 1.0f - bary[1] - bary[2]
124 Объявляет — const bool intersects = (bary.minCoeff() >= 0.0f) && (bary.maxCoeff() <= 1.0f);
126 Возвращает {intersects, bary}
```

<a id="sym-497193"></a>

## ClosestMeshCoordToPoint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurementHelper.h, строка 129 · function

```
BCoordExt ClosestMeshCoordToPoint(const HalfEdgeMesh<float> & heMesh,const Eigen::Matrix<float,3,-1> & vertices,int startVertexIndex,const Eigen::Vector3f & query)
```

AST · строки 129–293

```
131 Объявляет — BCoordExt currCoord{{{startVertexIndex, startVertexIndex, startVertexIndex}, {1.0f, 0.0f, 0.0f}}, BarycentricCoordinatesType::Vertex};
132 Объявляет — int currHalfEdge = heMesh.vertexEdge[startVertexIndex];
133 Объявляет — bool converged = false;
134 Объявляет — float bestDist = (vertices.col(startVertexIndex) - query).squaredNorm();
136 Цикл с условием — while (!converged)
138   Записывает в converged значение true
139   Объявляет — BCoordExt nextCoord = currCoord;
140   Объявляет — int nextHalfEdge = currHalfEdge;
141   Если (currCoord.IsVertex())
143     Если (heMesh.halfEdges[currHalfEdge].v0 != currCoord.bc.Index(0))
146       Возвращает currCoord
149     Объявляет — bool isBorderVertex = false;
150     Объявляет — int stepHalfEdge = currHalfEdge;
151     Тело цикла — do
153       Объявляет — const int vID0 = heMesh.halfEdges[stepHalfEdge].v0;
154       Если (vID0 != heMesh.halfEdges[currHalfEdge].v0)
157         Возвращает currCoord
159       Объявляет — const int vID1 = heMesh.halfEdges[stepHalfEdge].v1;
160       Объявляет — auto [t, dist] = PointToSegmentSquared(query, vertices.col(vID0), vertices.col(vID1));
161       Если (dist < bestDist)
163         Записывает в bestDist значение dist
164         Если (t <= 0)
167           Возвращает currCoord
169         Иначе
169           Если (t >= 1)
172             Записывает в nextCoord.bc значение {{vID1, vID1, vID1}, {1.0f, 0.0f, 0.0f}}
173             Записывает в nextCoord.type значение BarycentricCoordinatesType::Vertex
174             Записывает в converged значение false
175             Записывает в nextHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
177           Иначе
179             Записывает в nextCoord.bc значение {{vID0, vID1, vID1}, {1.0f - t, t, 0.0f}}
180             Записывает в nextCoord.type значение BarycentricCoordinatesType::Edge
181             Записывает в converged значение false
182             Записывает в nextHalfEdge значение stepHalfEdge
186       Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].dual
187       Если (stepHalfEdge < 0)
190         Если (isBorderVertex)
193           Записывает в stepHalfEdge значение currHalfEdge
195         Иначе
197           Записывает в isBorderVertex значение true
198           Записывает в stepHalfEdge значение currHalfEdge
200           Цикл с условием — while (heMesh.halfEdges[heMesh.halfEdges[stepHalfEdge].prev].dual >= 0)
202             Записывает в stepHalfEdge значение heMesh.halfEdges[heMesh.halfEdges[stepHalfEdge].prev].dual
206       Иначе
208         Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
151     Условие продолжения — (stepHalfEdge != currHalfEdge)
214   Иначе
214     Если (currCoord.IsEdge())
217       Объявляет — Eigen::Vector2i faceHalfEdges{ currHalfEdge, heMesh.halfEdges[currHalfEdge].dual };
218       Объявляет — int iter = 0;
219       Перебор — for (int faceHalfEdge : faceHalfEdges)
221         Если (faceHalfEdge < 0)
221           Переходит к следующей итерации — continue;
224         Объявляет — Eigen::Vector3i indices;
225         Объявляет — int currIdx = 0;
226         Объявляет — int stepHalfEdge = faceHalfEdge;
227         Тело цикла — do
229           Записывает в indices[currIdx++] значение heMesh.halfEdges[stepHalfEdge].v0
230           Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
227         Условие продолжения — (stepHalfEdge != faceHalfEdge && currIdx < 3)
234         Объявляет — BCoordExt faceCoord{{indices, ClosestPointOnTriangle(query, vertices.col(indices[0]), vertices.col(indices[1]), vertices.col(indices[2]))}, BarycentricCoordinatesType::Face};
235         Объявляет — float dist = (vertices(Eigen::all, faceCoord.bc.Indices()) * faceCoord.bc.Weights() - query).squaredNorm();
236         Если (dist < bestDist)
238           Записывает в bestDist значение dist
239           Записывает в nextCoord значение faceCoord
240           Записывает в converged значение false
241           Записывает в nextHalfEdge значение faceHalfEdge
243         Операция — iter++
247     Иначе
247       Если (currCoord.IsFace())
250         Объявляет — int stepHalfEdge = currHalfEdge;
251         Тело цикла — do
253           Объявляет — const int vID0 = heMesh.halfEdges[stepHalfEdge].v0;
254           Объявляет — const int vID1 = heMesh.halfEdges[stepHalfEdge].v1;
255           Объявляет — auto [t, dist] = PointToSegmentSquared(query, vertices.col(vID0), vertices.col(vID1));
256           Если (dist < bestDist)
258             Записывает в bestDist значение dist
259             Если (t <= 0)
262               Записывает в nextCoord.bc значение {{vID0, vID0, vID0}, {1.0f, 0.0f, 0.0f}}
263               Записывает в nextCoord.type значение BarycentricCoordinatesType::Vertex
264               Записывает в converged значение false
265               Записывает в nextHalfEdge значение stepHalfEdge
267             Иначе
267               Если (t >= 1)
270                 Записывает в nextCoord.bc значение {{vID1, vID1, vID1}, {1.0f, 0.0f, 0.0f}}
271                 Записывает в nextCoord.type значение BarycentricCoordinatesType::Vertex
272                 Записывает в converged значение false
273                 Записывает в nextHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
275               Иначе
277                 Записывает в nextCoord.bc значение {{vID0, vID1, vID1}, {1.0f - t, t, 0.0f}}
278                 Записывает в nextCoord.type значение BarycentricCoordinatesType::Edge
279                 Записывает в converged значение false
280                 Записывает в nextHalfEdge значение stepHalfEdge
283           Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
251         Условие продолжения — (stepHalfEdge != currHalfEdge)
288   Записывает в currCoord значение nextCoord
289   Записывает в currHalfEdge значение nextHalfEdge
292 Возвращает currCoord
```

<a id="sym-497194"></a>

## ClosestMeshCoordToLine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyMeasurementHelper.h, строка 296 · function

```
BCoordExt ClosestMeshCoordToLine(const HalfEdgeMesh<float> & heMesh,const Eigen::Matrix<float,3,-1> & vertices,int startVertexIndex,const Eigen::Vector3f & origin,const Eigen::Vector3f & direction)
```

AST · строки 296–477

```
298 Объявляет — const Eigen::Vector3f dir = direction.normalized();
299 Объявляет — BCoordExt currCoord{{{startVertexIndex, startVertexIndex, startVertexIndex}, {1.0f, 0.0f, 0.0f}}, BarycentricCoordinatesType::Vertex};
300 Объявляет — int currHalfEdge = heMesh.vertexEdge[startVertexIndex];
301 Объявляет — bool converged = false;
302 Объявляет — float bestDist = PointToLineDistanceSquared(vertices.col(startVertexIndex), origin, dir);
303 Объявляет — const int maxIterations = 1000;
304 Объявляет — int iter = 0;
306 Цикл с условием — while (!converged && iter < maxIterations)
308   Записывает в converged значение true
309   Объявляет — BCoordExt nextCoord = currCoord;
310   Объявляет — int nextHalfEdge = currHalfEdge;
311   Операция — iter++
312   Если (currCoord.IsVertex())
314     Если (heMesh.halfEdges[currHalfEdge].v0 != currCoord.bc.Index(0))
317       Возвращает currCoord
320     Объявляет — bool isBorderVertex = false;
321     Объявляет — int stepHalfEdge = currHalfEdge;
322     Тело цикла — do
324       Объявляет — const int vID0 = heMesh.halfEdges[stepHalfEdge].v0;
325       Если (vID0 != heMesh.halfEdges[currHalfEdge].v0)
328         Возвращает currCoord
330       Объявляет — const int vID1 = heMesh.halfEdges[stepHalfEdge].v1;
331       Объявляет — auto [t, dist] = SegmentToLineDistanceSquared(vertices.col(vID0), vertices.col(vID1), origin, dir);
332       Если (dist < bestDist)
334         Записывает в bestDist значение dist
335         Если (t <= 0)
338           Возвращает currCoord
340         Иначе
340           Если (t >= 1)
342             Записывает в nextCoord.bc значение {{vID1, vID1, vID1}, {1.0f, 0.0f, 0.0f}}
343             Записывает в nextCoord.type значение BarycentricCoordinatesType::Vertex
344             Записывает в converged значение false
345             Записывает в nextHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
347           Иначе
349             Записывает в nextCoord.bc значение {{vID0, vID1, vID1}, {1.0f - t, t, 0.0f}}
350             Записывает в nextCoord.type значение BarycentricCoordinatesType::Edge
351             Записывает в converged значение false
352             Записывает в nextHalfEdge значение stepHalfEdge
356       Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].dual
357       Если (stepHalfEdge < 0)
360         Если (isBorderVertex)
363           Записывает в stepHalfEdge значение currHalfEdge
365         Иначе
367           Записывает в isBorderVertex значение true
368           Записывает в stepHalfEdge значение currHalfEdge
370           Цикл с условием — while (heMesh.halfEdges[heMesh.halfEdges[stepHalfEdge].prev].dual >= 0)
372             Записывает в stepHalfEdge значение heMesh.halfEdges[heMesh.halfEdges[stepHalfEdge].prev].dual
376       Иначе
378         Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
322     Условие продолжения — (stepHalfEdge != currHalfEdge)
384   Иначе
384     Если (currCoord.IsEdge())
388       Объявляет — Eigen::Vector2i faceHalfEdges{ currHalfEdge, heMesh.halfEdges[currHalfEdge].dual };
390       Объявляет — bool found = false;
391       Перебор — for (int faceHalfEdge : faceHalfEdges)
393         Если (faceHalfEdge < 0)
393           Переходит к следующей итерации — continue;
396         Объявляет — int stepHalfEdge = heMesh.halfEdges[faceHalfEdge].next;
397         Тело цикла — do
399           Объявляет — const int vID0 = heMesh.halfEdges[stepHalfEdge].v0;
400           Объявляет — const int vID1 = heMesh.halfEdges[stepHalfEdge].v1;
401           Объявляет — auto [t, dist] = SegmentToLineDistanceSquared(vertices.col(vID0), vertices.col(vID1), origin, dir);
402           Если (dist < bestDist)
404             Записывает в found значение true
405             Записывает в bestDist значение dist
406             Если (t <= 0)
409               Записывает в nextCoord.bc значение {{vID0, vID0, vID1}, {1.0f, 0.0f, 0.0f}}
410               Записывает в nextCoord.type значение BarycentricCoordinatesType::Vertex
411               Записывает в converged значение false
412               Записывает в nextHalfEdge значение stepHalfEdge
414             Иначе
414               Если (t >= 1)
417                 Записывает в nextCoord.bc значение {{vID1, vID1, vID1}, {1.0f, 0.0f, 0.0f}}
418                 Записывает в nextCoord.type значение BarycentricCoordinatesType::Vertex
419                 Записывает в converged значение false
420                 Записывает в nextHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
422               Иначе
424                 Записывает в nextCoord.bc значение {{vID0, vID1, vID1}, {1.0f - t, t, 0.0f}}
425                 Записывает в nextCoord.type значение BarycentricCoordinatesType::Edge
426                 Записывает в converged значение false
427                 Записывает в nextHalfEdge значение stepHalfEdge
430           Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
397         Условие продолжения — (stepHalfEdge != faceHalfEdge)
435       Если (!found)
437         Перебор — for (int faceHalfEdge : faceHalfEdges)
439           Если (faceHalfEdge < 0)
439             Переходит к следующей итерации — continue;
442           Объявляет — Eigen::Vector3i indices;
443           Объявляет — Eigen::Vector3i heEdges;
444           Объявляет — int currIdx = 0;
445           Объявляет — int stepHalfEdge = faceHalfEdge;
446           Тело цикла — do
448             Записывает в indices[currIdx] значение heMesh.halfEdges[stepHalfEdge].v0
449             Записывает в heEdges[currIdx] значение stepHalfEdge
450             Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
451             Операция — currIdx++
446           Условие продолжения — (stepHalfEdge != faceHalfEdge && currIdx < 3)
455           Объявляет — auto [intersect, bc] = IntersectLineAndTriangle(origin, dir, vertices.col(indices[0]), vertices.col(indices[1]), vertices.col(indices[2]));
456           Если (intersect)
458             Объявляет — BCoordExt faceCoord({{indices, bc}, BarycentricCoordinatesType::Face});
459             Объявляет — float dist = PointToLineDistanceSquared(vertices(Eigen::all, faceCoord.bc.Indices()) * faceCoord.bc.Weights(), origin, dir);
460             Если (dist < bestDist)
462               Записывает в bestDist значение dist
463               Записывает в nextCoord значение faceCoord
465               Записывает в nextHalfEdge значение faceHalfEdge
472   Записывает в currCoord значение nextCoord
473   Записывает в currHalfEdge значение nextHalfEdge
476 Возвращает currCoord
```

<a id="sym-497195"></a>

## __anon849f52d80111::SparseMatrixPCA::pcaModCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 81 · function

```
int __anon849f52d80111::SparseMatrixPCA::pcaModCount()
```

AST · строки 81–89

```
83 Объявляет — int i = 0;
84 Перебор — for (const auto& m : mods)
86   Обновляет i операцией += с m.cols()
88 Возвращает i
```

<a id="sym-497196"></a>

## __anon849f52d80111::SparseMatrixPCA::numColsForRows

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 91 · function

```
int __anon849f52d80111::SparseMatrixPCA::numColsForRows(const std::vector<int> & rows)
```

AST · строки 91–99

```
93 Объявляет — int totalCols = 0;
94 Перебор — for (int ri : rows)
96   Обновляет totalCols операцией += с static_cast<int>(colIndicesPerRow[ri].size())
98 Возвращает totalCols
```

<a id="sym-497197"></a>

## __anon849f52d80111::SparseMatrixPCA::ReadFromDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 101 · function

```
void __anon849f52d80111::SparseMatrixPCA::ReadFromDNA(const dna::Reader * reader,std::string model_name)
```

AST · строки 101–161

```
103 Объявляет — auto modelStr64 = reader->getMetaDataValue(model_name.c_str());
104 Если (modelStr64.size() == 0u)
106   Завершает вызов без значения
108 Объявляет — auto modelStr = TITAN_NAMESPACE::Base64Decode(std::string { modelStr64.begin(), modelStr64.end() });
109 Объявляет — auto stream = pma::makeScoped<trio::MemoryStream>(modelStr.size());
110 Вызывает stream->open()
111 Вызывает stream->write(modelStr.data(), modelStr.size())
112 Вызывает stream->seek(0)
113 Вызывает modelStr.clear()
114 Объявляет — terse::BinaryInputArchive<trio::MemoryStream> archive { stream.get() };
116 Объявляет — std::vector<std::uint32_t> rows;
117 Объявляет — std::vector<std::uint32_t> cols;
118 Объявляет — std::vector<float> values;
120 Объявляет — SparseMatrix<float>::Index colCount;
121 Объявляет — SparseMatrix<float>::Index rowCount;
122 Вызывает archive(colCount)
123 Вызывает archive(rowCount)
124 Вызывает archive(rows)
125 Вызывает archive(cols)
126 Вызывает archive(values)
127 Вызывает CARBON_ASSERT(rows.size() == cols.size(), "Model matrix has wrong entries")
128 Вызывает CARBON_ASSERT(rows.size() == values.size(), "Model matrix has wrong entries")
129 Объявляет — std::vector<Eigen::Triplet<float>> triplets;
130 Вызывает triplets.reserve(values.size())
131 Цикл — for (size_t j = 0; j < rows.size(); j++)
133   Вызывает triplets.push_back(Eigen::Triplet<float>(rows[j], cols[j], values[j]))
135 Вызывает mean.resize(rowCount, colCount)
136 Вызывает mean.setFromTriplets(triplets.begin(), triplets.end())
138 Объявляет — auto archiveDynMatrix = [&](Eigen::MatrixXf& matrix) { Eigen::MatrixXf::Index colCount; Eigen::MatrixXf::Index rowCount; archive(colCount); archive(rowCount); std::vector<float> values; archive(values); matrix = Eigen::Map<Eigen::MatrixXf> { values.data(), rowCount, colCount }; };
149 Объявляет — decltype(mods)::size_type modCount;
150 Вызывает archive(modCount)
152 Вызывает mods.resize(modCount)
153 Цикл — for (std::size_t mi = 0u; mi < modCount; ++mi)
155   Вызывает archiveDynMatrix(mods[mi])
158 Вызывает archive(rowsPerPart)
159 Вызывает archive(colIndicesPerRow)
160 Вызывает archiveDynMatrix(globalToMods)
```

<a id="sym-497198"></a>

## __anon849f52d80111::SparseMatrixPCA::ReadFromDNA::__anon849f52d80202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 139 · function

```
__anon849f52d80111::SparseMatrixPCA::ReadFromDNA::__anon849f52d80202(Eigen::MatrixXf& matrix)
```

Лямбда AST · строки 139–147

```
138 Захват лямбды — [&]
140 Объявляет — Eigen::MatrixXf::Index colCount;
141 Объявляет — Eigen::MatrixXf::Index rowCount;
142 Вызывает archive(colCount)
143 Вызывает archive(rowCount)
144 Объявляет — std::vector<float> values;
145 Вызывает archive(values)
146 Записывает в matrix значение Eigen::Map<Eigen::MatrixXf> { values.data(), rowCount, colCount }
```

<a id="sym-497199"></a>

## __anon849f52d80111::SparseMatrixPCA::WriteToStream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 163 · function

```
void __anon849f52d80111::SparseMatrixPCA::WriteToStream(trio::BoundedIOStream * stream)
```

AST · строки 163–198

```
165 Объявляет — terse::BinaryOutputArchive<trio::BoundedIOStream> archive { stream };
166 Объявляет — std::string serializationVersion = ("0.0.2");
167 Вызывает archive(serializationVersion)
168 Объявляет — std::vector<std::uint32_t> rows;
169 Объявляет — std::vector<std::uint32_t> cols;
170 Объявляет — std::vector<float> values;
171 Цикл — for (int k = 0; k < mean.outerSize(); ++k)
173   Цикл — for (SparseMatrix<float>::InnerIterator it(mean, k); it; ++it)
175     Вызывает rows.push_back(it.row())
176     Вызывает cols.push_back(it.col())
177     Вызывает values.push_back(it.value())
180 Вызывает archive(mean.cols())
181 Вызывает archive(mean.rows())
182 Вызывает archive(rows)
183 Вызывает archive(cols)
184 Вызывает archive(values)
185 Вызывает archive(mods.size())
186 Перебор — for (const auto& mod : mods)
188   Вызывает archive(mod.cols())
189   Вызывает archive(mod.rows())
190   Вызывает archive(std::vector<float>(mod.data(), mod.data() + mod.size()))
193 Вызывает archive(rowsPerPart)
194 Вызывает archive(colIndicesPerRow)
195 Вызывает archive(globalToMods.cols())
196 Вызывает archive(globalToMods.rows())
197 Вызывает archive(std::vector<float>(globalToMods.data(), globalToMods.data() + globalToMods.size()))
```

<a id="sym-497200"></a>

## __anon849f52d80111::SparseMatrixPCA::ReadFromStream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 200 · function

```
void __anon849f52d80111::SparseMatrixPCA::ReadFromStream(trio::BoundedIOStream * stream)
```

AST · строки 200–258

```
202 Объявляет — terse::BinaryInputArchive<trio::BoundedIOStream> archive { stream };
203 Объявляет — std::string serializationVersion;
204 Вызывает archive(serializationVersion)
206 Если (serializationVersion != "0.0.2")
208   Вызывает CARBON_CRITICAL("Serialization version mismatch: expected 0.0.2, got {}", serializationVersion.c_str())
211 Объявляет — std::vector<std::uint32_t> rows;
212 Объявляет — std::vector<std::uint32_t> cols;
213 Объявляет — std::vector<float> values;
215 Объявляет — SparseMatrix<float>::Index colCount;
216 Объявляет — SparseMatrix<float>::Index rowCount;
217 Вызывает archive(colCount)
218 Вызывает archive(rowCount)
219 Вызывает archive(rows)
220 Вызывает archive(cols)
221 Вызывает archive(values)
222 Вызывает CARBON_ASSERT(rows.size() == cols.size(), "Model matrix has wrong entries")
223 Объявляет — std::vector<Eigen::Triplet<float>> triplets;
224 Вызывает triplets.reserve(values.size())
225 Вызывает CARBON_ASSERT(rows.size() == values.size(), "Model matrix has wrong entries")
226 Цикл — for (size_t j = 0; j < rows.size(); j++)
228   Вызывает triplets.push_back(Eigen::Triplet<float>(rows[j], cols[j], values[j]))
231 Вызывает mean.resize(rowCount, colCount)
232 Вызывает mean.setFromTriplets(triplets.begin(), triplets.end())
235 Объявляет — auto archiveDynMatrix = [&](Eigen::MatrixXf& matrix) { Eigen::MatrixXf::Index colCount; Eigen::MatrixXf::Index rowCount; archive(colCount); archive(rowCount); std::vector<float> values; archive(values); matrix = Eigen::Map<Eigen::MatrixXf> { values.data(), rowCount, colCount }; };
246 Объявляет — decltype(mods)::size_type modCount;
247 Вызывает archive(modCount)
249 Вызывает mods.resize(modCount)
250 Цикл — for (std::size_t mi = 0u; mi < modCount; ++mi)
252   Вызывает archiveDynMatrix(mods[mi])
255 Вызывает archive(rowsPerPart)
256 Вызывает archive(colIndicesPerRow)
257 Вызывает archiveDynMatrix(globalToMods)
```

<a id="sym-497201"></a>

## __anon849f52d80111::SparseMatrixPCA::ReadFromStream::__anon849f52d80302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 236 · function

```
__anon849f52d80111::SparseMatrixPCA::ReadFromStream::__anon849f52d80302(Eigen::MatrixXf& matrix)
```

Лямбда AST · строки 236–244

```
235 Захват лямбды — [&]
237 Объявляет — Eigen::MatrixXf::Index colCount;
238 Объявляет — Eigen::MatrixXf::Index rowCount;
239 Вызывает archive(colCount)
240 Вызывает archive(rowCount)
241 Объявляет — std::vector<float> values;
242 Вызывает archive(values)
243 Записывает в matrix значение Eigen::Map<Eigen::MatrixXf> { values.data(), rowCount, colCount }
```

<a id="sym-497202"></a>

## __anon849f52d80111::SparseMatrixPCA::calculateResult

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 260 · function

```
SparseMatrix<float> __anon849f52d80111::SparseMatrixPCA::calculateResult(const Eigen::VectorXf & global)
```

AST · строки 260–291

```
262 Объявляет — auto pcaCoeffAllRegions = globalToMods * global;
263 Объявляет — std::size_t inputOffset = 0;
264 Объявляет — auto result = mean;
265 Цикл — for (int ri = 0; ri < mods.size(); ++ri)
267   Объявляет — const auto& mod = mods[ri];
268   Объявляет — auto pcaCoeff = pcaCoeffAllRegions.middleRows(inputOffset, mod.cols()).transpose().array();
269   Объявляет — Eigen::VectorXf regionResult = mod.col(0) * pcaCoeff[0];
271   Цикл — for (int mi = 1; mi < mod.cols(); ++mi)
273     Обновляет regionResult операцией += с mod.col(mi) * pcaCoeff[mi]
276   Обновляет inputOffset операцией += с mod.cols()
278   Объявляет — int jOffset = 0;
279   Цикл — for (int i = 0; i < rowsPerPart[ri].size(); ++i)
281     Объявляет — const auto rowIndex = rowsPerPart[ri][i];
282     Цикл — for (std::uint16_t j = 0; j < colIndicesPerRow[rowIndex].size(); ++j)
284       Объявляет — const auto ji = colIndicesPerRow[rowIndex][j];
285       Обновляет result.coeffRef(rowIndex, ji) операцией += с regionResult[jOffset]
286       Операция — jOffset++
290 Возвращает result
```

<a id="sym-497203"></a>

## __anon849f52d80111::PoseLogicFromString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 295 · function

```
std::shared_ptr<BodyLogic<T>> __anon849f52d80111::PoseLogicFromString(const std::vector<std::string> & lines,const std::shared_ptr<BodyLogic<T>> & rl,const std::shared_ptr<BodyGeometry<T>> & bg,const std::vector<int> & coreJoints,const std::string controlNamePrefix="pose_")
```

AST · строки 295–538

```
302 Объявляет — std::shared_ptr<BodyLogic<T>> logic = rl->Clone();
305 Объявляет — static const std::array<std::string, 6> dofNames = { "tx", "ty", "tz", "rx", "ry", "rz" };
306 Объявляет — auto getDofIndex = [&](const std::string& name) { for (int id = 0; id < 6; id++) { if (dofNames[id] == name) { return id; } } return -1; };
319 Объявляет — std::regex parameterEx("(\\S*)\\s*\\[\\s*([+-]?[0-9]*[.]?[0-9]+)\\s*,\\s*([+-]?[0-9]*[.]?[0-9]+),\\s*([+-]?[0-9]*[.]?[0-9]+)\\s*\\]\\s*->\\s*(.*)");
320 Объявляет — std::regex jointEx("\\s*([+-]?[0-9]*[.]?[0-9]+)\\s*\\*\\s*(\\w*).([tr][xyz])\\s*,*");
323 Объявляет — std::smatch res;
325 Объявляет — std::vector<Eigen::Triplet<T>> jointTriplets;
327 Объявляет — SparseMatrix<T> jointMatrix = logic->GetJointMatrix(0);
328 Объявляет — auto replaceAllLR = [](std::string s, char side) { const std::string from = "_LR"; const std::string to(1, side); size_t pos = 0; while ((pos = s.find(from, pos)) != std::string::npos) { s.replace(pos + 1, from.length() - 1, to); pos += to.length(); } return s; };
341 Операция — struct DriverControlDef { std::pair<T, T> bounds; std::vector<std::tuple<int, int, T>> jointMappings; // jointId, dofId, weight }
345 Объявляет — std::map<std::string, DriverControlDef> driverControlDefs;
347 Объявляет — const auto parseLine = [&](const std::string& line) { if (std::regex_search(line, res, parameterEx) && (res.size() == 6)) { std::string controlName = res[1].str(); const T limitMin = static_cast<T>(std::stod(res[2])); const T limitMax = static_cast<T>(std::stod(res[3])); const std::string jointData = res[5]; if (controlName.starts_with("pelvis") || controlName.starts_with("root")) { // Root: translation only. All rotation goes through pelvis. if (controlName.starts_with("root.r")) return; std::string name = controlNamePrefix + "rigid_" + controlName; const int guiIndex = logic->NumGUIControls(); const int rawIndex = logic->NumRawControls(); logic->GuiControlNames().push_back(name); logic->RawControlNames().push_back(name); logic->GuiToRawMapping().push_back({ guiIndex, rawIndex, limitMin, limitMax, 1.0f, 0.0f }); logic->GuiControlRanges().conservativeResize(2, logic->GuiControlRanges().cols() + 1); logic->GuiControlRanges()(0, guiIndex) = limitMin; logic->GuiControlRanges()(1, guiIndex) = limitMax; jointMatrix.conservativeResize(jointMatrix.rows(), jointMatrix.cols() + 1); for (std::sregex_iterator i = std::sregex_iterator(jointData.begin(), jointData.end(), jointEx); i != std::sregex_iterator(); i++) { std::smatch jmap = *i; if (jmap.size() == 4) { const int jointId = bg->GetJointIndex(jmap[2]); const int dofId = getDofIndex(jmap[3]); const T weight = static_cast<T>(std::stod(jmap[1])); if ((jointId < 0) || (dofId < 0)) { continue; } jointMatrix.coeffRef(jointId * 9 + dofId, rawIndex) = weight; } } } else { DriverControlDef def; def.bounds = {limitMin, limitMax}; for (std::sregex_iterator i = std::sregex_iterator(jointData.begin(), jointData.end(), jointEx); i != std::sregex_iterator(); i++) { std::smatch jmap = *i; if (jmap.size() == 4) { const int jointId = bg->GetJointIndex(jmap[2]); const int dofId = getDofIndex(jmap[3]); const T weight = static_cast<T>(std::stod(jmap[1])); if ((jointId >= 0) && (dofId >= 0)) { def.jointMappings.push_back({jointId, dofId, weight}); } } } driverControlDefs[controlName] = def; } } };
419 Перебор — for (const auto& line : lines)
421   Если (line.empty() || (line[0] == '#'))
423     Переходит к следующей итерации — continue;
426   Если (line.find("_LR") != std::string::npos)
428     Вызывает parseLine(replaceAllLR(line, 'l'))
429     Вызывает parseLine(replaceAllLR(line, 'r'))
430   Иначе
432     Вызывает parseLine(line)
438 Объявляет — const int pelvisJointId = bg->GetJointIndex("pelvis");
439 Если (pelvisJointId >= 0)
441   Цикл — for (int dof = 0; dof < 3; ++dof)
443     Объявляет — std::string name = controlNamePrefix + "rigid_pelvis.r" + std::string(1, "xyz"[dof]);
444     Если (std::find(logic->GuiControlNames().begin(), logic->GuiControlNames().end(), name) != logic->GuiControlNames().end())
445       Переходит к следующей итерации — continue;
446     Объявляет — const int guiIndex = logic->NumGUIControls();
447     Объявляет — const int rawIndex = logic->NumRawControls();
448     Вызывает logic->GuiControlNames().push_back(name)
449     Вызывает logic->RawControlNames().push_back(name)
450     Вызывает logic->GuiToRawMapping().push_back({ guiIndex, rawIndex, T(-180), T(180), T(1), T(0) })
451     Вызывает logic->GuiControlRanges().conservativeResize(2, logic->GuiControlRanges().cols() + 1)
452     Записывает в logic->GuiControlRanges()(0, guiIndex) значение T(-180)
453     Записывает в logic->GuiControlRanges()(1, guiIndex) значение T(180)
454     Вызывает jointMatrix.conservativeResize(jointMatrix.rows(), jointMatrix.cols() + 1)
455     Записывает в jointMatrix.coeffRef(pelvisJointId * 9 + 3 + dof, rawIndex) значение T(1)
460 Перебор — for (int ji : coreJoints)
462   Если (ji < 2)
464     Переходит к следующей итерации — continue;
466   Объявляет — int i = 0;
467   Объявляет — const std::string jointName = bg->GetJointNames()[ji];
469   Объявляет — T limitMin = static_cast<T>(-CARBON_PI / 8.0);
470   Объявляет — T limitMax = static_cast<T>(CARBON_PI / 8.0);
472   Если (jointName.find("toe_", 0) != std::string::npos)
474     Переходит к следующей итерации — continue;
481   Объявляет — const bool isThumbBase = jointName.starts_with("thumb_01");
482   Если (!isThumbBase)
484     Перебор — for (const auto& prefix : { "pinky_0", "ring_0", "index_0", "thumb_0", "middle_0" })
486       Если (jointName.starts_with(prefix))
488         Записывает в limitMin значение static_cast<T>(-0.1)
489         Записывает в limitMax значение static_cast<T>(1.2)
490         Записывает в i значение 2
491         Выходит из ближайшего цикла или switch — break;
496   Цикл — for (; i < 3; ++i)
498     Объявляет — const int guiIndex = logic->NumGUIControls();
499     Объявляет — const int rawIndex = logic->NumRawControls();
500     Объявляет — std::string name = controlNamePrefix + "driver_" + jointName + "." + dofNames[3 + i];
502     Объявляет — std::string controlKey = jointName + "." + dofNames[3 + i];
503     Объявляет — T finalLimitMin = limitMin;
504     Объявляет — T finalLimitMax = limitMax;
506     Объявляет — auto defIt = driverControlDefs.find(controlKey);
507     Если (defIt != driverControlDefs.end())
509       Записывает в finalLimitMin значение defIt->second.bounds.first
510       Записывает в finalLimitMax значение defIt->second.bounds.second
513     Вызывает logic->GuiControlNames().push_back(name)
514     Вызывает logic->RawControlNames().push_back(name)
515     Вызывает logic->GuiToRawMapping().push_back({ guiIndex, rawIndex, finalLimitMin, finalLimitMax, 1.0f, 0.0f })
516     Вызывает logic->GuiControlRanges().conservativeResize(2, logic->GuiControlRanges().cols() + 1)
517     Записывает в logic->GuiControlRanges()(0, guiIndex) значение finalLimitMin
518     Записывает в logic->GuiControlRanges()(1, guiIndex) значение finalLimitMax
519     Вызывает jointMatrix.conservativeResize(jointMatrix.rows(), jointMatrix.cols() + 1)
521     Если (defIt != driverControlDefs.end() && !defIt->second.jointMappings.empty())
523       Перебор — for (const auto& [mappedJointId, mappedDofId, weight] : defIt->second.jointMappings)
525         Записывает в jointMatrix.coeffRef(mappedJointId * 9 + mappedDofId, rawIndex) значение weight
528     Иначе
530       Записывает в jointMatrix.coeffRef(ji * 9 + 3 + i, rawIndex) значение 1.0f
535 Записывает в logic->GetJointMatrix(0) значение jointMatrix
537 Возвращает logic
```

<a id="sym-497204"></a>

## __anon849f52d80111::PoseLogicFromString::__anon849f52d80402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 307 · function

```
__anon849f52d80111::PoseLogicFromString::__anon849f52d80402(const std::string& name)
```

Лямбда AST · строки 307–316

```
306 Захват лямбды — [&]
308 Цикл — for (int id = 0; id < 6; id++)
310   Если (dofNames[id] == name)
312     Возвращает id
315 Возвращает -1
```

<a id="sym-497205"></a>

## __anon849f52d80111::PoseLogicFromString::__anon849f52d80502

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 329 · function

```
__anon849f52d80111::PoseLogicFromString::__anon849f52d80502(std::string s, char side)
```

Лямбда AST · строки 329–339

```
328 Захват лямбды — []
330 Объявляет — const std::string from = "_LR";
331 Объявляет — const std::string to(1, side);
332 Объявляет — size_t pos = 0;
333 Цикл с условием — while ((pos = s.find(from, pos)) != std::string::npos)
335   Вызывает s.replace(pos + 1, from.length() - 1, to)
336   Обновляет pos операцией += с to.length()
338 Возвращает s
```

<a id="sym-497206"></a>

## __anon849f52d80111::PoseLogicFromString::__anon849f52d80602

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 348 · function

```
__anon849f52d80111::PoseLogicFromString::__anon849f52d80602(const std::string& line)
```

Лямбда AST · строки 348–417

```
347 Захват лямбды — [&]
349 Если (std::regex_search(line, res, parameterEx) && (res.size() == 6))
351   Объявляет — std::string controlName = res[1].str();
352   Объявляет — const T limitMin = static_cast<T>(std::stod(res[2]));
353   Объявляет — const T limitMax = static_cast<T>(std::stod(res[3]));
354   Объявляет — const std::string jointData = res[5];
356   Если (controlName.starts_with("pelvis") || controlName.starts_with("root"))
359     Если (controlName.starts_with("root.r"))
360       Завершает вызов без значения
362     Объявляет — std::string name = controlNamePrefix + "rigid_" + controlName;
364     Объявляет — const int guiIndex = logic->NumGUIControls();
365     Объявляет — const int rawIndex = logic->NumRawControls();
366     Вызывает logic->GuiControlNames().push_back(name)
367     Вызывает logic->RawControlNames().push_back(name)
368     Вызывает logic->GuiToRawMapping().push_back({ guiIndex, rawIndex, limitMin, limitMax, 1.0f, 0.0f })
369     Вызывает logic->GuiControlRanges().conservativeResize(2, logic->GuiControlRanges().cols() + 1)
370     Записывает в logic->GuiControlRanges()(0, guiIndex) значение limitMin
371     Записывает в logic->GuiControlRanges()(1, guiIndex) значение limitMax
373     Вызывает jointMatrix.conservativeResize(jointMatrix.rows(), jointMatrix.cols() + 1)
375     Цикл — for (std::sregex_iterator i = std::sregex_iterator(jointData.begin(), jointData.end(), jointEx); i != std::sregex_iterator(); i++)
377       Объявляет — std::smatch jmap = *i;
378       Если (jmap.size() == 4)
380         Объявляет — const int jointId = bg->GetJointIndex(jmap[2]);
381         Объявляет — const int dofId = getDofIndex(jmap[3]);
382         Объявляет — const T weight = static_cast<T>(std::stod(jmap[1]));
384         Если ((jointId < 0) || (dofId < 0))
386           Переходит к следующей итерации — continue;
389         Записывает в jointMatrix.coeffRef(jointId * 9 + dofId, rawIndex) значение weight
393   Иначе
395     Объявляет — DriverControlDef def;
396     Записывает в def.bounds значение {limitMin, limitMax}
398     Цикл — for (std::sregex_iterator i = std::sregex_iterator(jointData.begin(), jointData.end(), jointEx); i != std::sregex_iterator(); i++)
400       Объявляет — std::smatch jmap = *i;
401       Если (jmap.size() == 4)
403         Объявляет — const int jointId = bg->GetJointIndex(jmap[2]);
404         Объявляет — const int dofId = getDofIndex(jmap[3]);
405         Объявляет — const T weight = static_cast<T>(std::stod(jmap[1]));
407         Если ((jointId >= 0) && (dofId >= 0))
409           Вызывает def.jointMappings.push_back({jointId, dofId, weight})
414     Записывает в driverControlDefs[controlName] значение def
```

<a id="sym-497207"></a>

## __anon849f52d80111::AddKeypointConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 540 · function

```
void __anon849f52d80111::AddKeypointConstraints(Cost<float> & cost,const DiffDataMatrix<float,3,-1> & vertices,const std::vector<std::pair<int,Eigen::Vector3f>> & keypointCorrespondences,const Eigen::VectorXf & vertexMask,float weight,int maxVertexIndex=-1,const std::string & tag="keypoints")
```

AST · строки 540–592

```
549 Если (keypointCorrespondences.empty() || weight <= 0.0f)
551   Завершает вызов без значения
554 Объявляет — std::vector<std::pair<int, Eigen::Vector3f>> filtered;
555 Если (maxVertexIndex >= 0)
557   Перебор — for (const auto& kp : keypointCorrespondences)
559     Если (kp.first >= 0 && kp.first < maxVertexIndex)
561       Вызывает filtered.push_back(kp)
565 Объявляет — const auto& keypoints = (maxVertexIndex >= 0) ? filtered : keypointCorrespondences;
566 Если (keypoints.empty())
568   Завершает вызов без значения
571 Объявляет — const int numKeypoints = static_cast<int>(keypoints.size());
572 Объявляет — Eigen::VectorXi keypointIndices(numKeypoints);
573 Объявляет — Eigen::Matrix<float, 3, -1> keypointTargets(3, numKeypoints);
574 Объявляет — Vector<float> keypointWeights = Vector<float>::Ones(numKeypoints);
582 Цикл — for (int i = 0; i < numKeypoints; ++i)
584   Записывает в keypointIndices[i] значение keypoints[i].first
585   Записывает в keypointTargets.col(i) значение keypoints[i].second
587 Операция — (void)vertexMask
589 Вызывает cost.Add(PointPointConstraintFunction<float, 3>::Evaluate( vertices, keypointIndices, keypointTargets, keypointWeights, weight), 1.0f, tag)
```

<a id="sym-497208"></a>

## __anon849f52d80111::AddJointConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 594 · function

```
void __anon849f52d80111::AddJointConstraints(Cost<float> & cost,const std::vector<Eigen::Transform<float,3,Eigen::Affine>> & worldMatrices,const Eigen::Matrix<float,-1,-1,Eigen::RowMajor> & worldMatricesJacobian,const std::vector<std::pair<int,Eigen::Vector3f>> & jointCorrespondences,const Eigen::VectorXf & jointMask,float weight)
```

AST · строки 594–636

```
602 Если (jointCorrespondences.empty() || weight <= 0.0f)
604   Завершает вызов без значения
607 Объявляет — const int numJointConstraints = static_cast<int>(jointCorrespondences.size());
608 Объявляет — Eigen::VectorXf jointResiduals(numJointConstraints * 3);
609 Объявляет — auto jointJacobian = std::make_shared<Eigen::Matrix<float, -1, -1, Eigen::RowMajor>>( numJointConstraints * 3, worldMatricesJacobian.cols());
612 Цикл — for (int i = 0; i < numJointConstraints; ++i)
614   Объявляет — const int jointIndex = jointCorrespondences[i].first;
615   Если (jointIndex >= 0 && jointIndex < static_cast<int>(worldMatrices.size()))
617     Объявляет — const Eigen::Vector3f jointPos = worldMatrices[jointIndex].translation();
618     Объявляет — const Eigen::Vector3f targetPos = jointCorrespondences[i].second;
619     Объявляет — float jointWeight = weight;
620     Если (jointMask.size() > 0 && jointIndex < static_cast<int>(jointMask.size()))
622       Обновляет jointWeight операцией *= с jointMask[jointIndex]
624     Записывает в jointResiduals.segment<3>(i * 3) значение jointWeight * (jointPos - targetPos)
626     Если (worldMatricesJacobian.rows() >= (jointIndex + 1) * 12)
628       Объявляет — const int baseRow = jointIndex * 12;
629       Записывает в jointJacobian->row(i * 3 + 0) значение jointWeight * worldMatricesJacobian.row(baseRow + 9)
630       Записывает в jointJacobian->row(i * 3 + 1) значение jointWeight * worldMatricesJacobian.row(baseRow + 10)
631       Записывает в jointJacobian->row(i * 3 + 2) значение jointWeight * worldMatricesJacobian.row(baseRow + 11)
635 Вызывает cost.Add(DiffData<float>(jointResiduals, std::make_shared<DenseJacobian<float>>(jointJacobian, 0)), 1.0f, "joints")
```

<a id="sym-497209"></a>

## __anon849f52d80111::AddViewport2DJointConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 638 · function

```
void __anon849f52d80111::AddViewport2DJointConstraints(Cost<float> & cost,const std::vector<Eigen::Transform<float,3,Eigen::Affine>> & worldMatrices,const Eigen::Matrix<float,-1,-1,Eigen::RowMajor> & worldMatricesJacobian,const Eigen::Matrix4f & projectionMatrix,const std::vector<Constraint2D> & constraints2D,const Eigen::VectorXf & jointMask,float weight,const std::string & tag)
```

AST · строки 638–728

```
648 Объявляет — int numJointConstraints = 0;
649 Перебор — for (const auto& c : constraints2D)
651   Если (c.isJoint && c.index >= 0 && c.index < static_cast<int>(worldMatrices.size()))
653     Операция — ++numJointConstraints
656 Если (numJointConstraints == 0)
658   Завершает вызов без значения
661 Объявляет — Eigen::VectorXf residuals2D(numJointConstraints * 2);
662 Объявляет — std::shared_ptr<Eigen::Matrix<float, -1, -1, Eigen::RowMajor>> jacobian2D;
664 Объявляет — const bool hasJointJacobian = worldMatricesJacobian.cols() > 0;
665 Если (hasJointJacobian)
667   Записывает в jacobian2D значение std::make_shared<Eigen::Matrix<float, -1, -1, Eigen::RowMajor>>( numJointConstraints * 2, worldMatricesJacobian.cols())
669   Вызывает jacobian2D->setZero()
672 Объявляет — int constraintIdx = 0;
673 Перебор — for (const auto& c : constraints2D)
675   Если (!c.isJoint || c.index < 0 || c.index >= static_cast<int>(worldMatrices.size()))
677     Переходит к следующей итерации — continue;
680   Объявляет — const Eigen::Vector3f pos3D = worldMatrices[c.index].translation();
681   Объявляет — const Eigen::Vector4f clipPos = projectionMatrix * Eigen::Vector4f(pos3D.x(), pos3D.y(), pos3D.z(), 1.0f);
682   Объявляет — const float w = clipPos.w();
683   Если (w <= 0.0f)
685     Вызывает residuals2D.segment<2>(constraintIdx * 2).setZero()
686     Операция — ++constraintIdx
687     Переходит к следующей итерации — continue;
690   Объявляет — const Eigen::Vector2f screenPos(clipPos.x() / w, clipPos.y() / w);
691   Объявляет — float constraintWeight = c.weight * weight;
692   Если (jointMask.size() > 0 && c.index < static_cast<int>(jointMask.size()))
694     Обновляет constraintWeight операцией *= с jointMask[c.index]
696   Записывает в residuals2D.segment<2>(constraintIdx * 2) значение constraintWeight * (screenPos - c.screenPosition)
698   Если (jacobian2D)
700     Объявляет — const float w2 = w * w;
701     Объявляет — Eigen::Matrix<float, 2, 3> dScreen_dPos3D;
702     Записывает в dScreen_dPos3D.row(0) значение (projectionMatrix.row(0).head<3>() * w - clipPos.x() * projectionMatrix.row(3).head<3>()) / w2
703     Записывает в dScreen_dPos3D.row(1) значение (projectionMatrix.row(1).head<3>() * w - clipPos.y() * projectionMatrix.row(3).head<3>()) / w2
705     Объявляет — const int baseRow = c.index * 12;
706     Если (worldMatricesJacobian.rows() >= baseRow + 12)
708       Объявляет — Eigen::Matrix<float, 3, -1> dPos3D_dParams(3, worldMatricesJacobian.cols());
709       Записывает в dPos3D_dParams.row(0) значение worldMatricesJacobian.row(baseRow + 9)
710       Записывает в dPos3D_dParams.row(1) значение worldMatricesJacobian.row(baseRow + 10)
711       Записывает в dPos3D_dParams.row(2) значение worldMatricesJacobian.row(baseRow + 11)
713       Записывает в jacobian2D->row(constraintIdx * 2 + 0) значение constraintWeight * (dScreen_dPos3D.row(0) * dPos3D_dParams)
714       Записывает в jacobian2D->row(constraintIdx * 2 + 1) значение constraintWeight * (dScreen_dPos3D.row(1) * dPos3D_dParams)
717   Операция — ++constraintIdx
720 Если (jacobian2D)
722   Вызывает cost.Add(DiffData<float>(residuals2D, std::make_shared<DenseJacobian<float>>(jacobian2D, 0)), 1.0f, tag)
724 Иначе
726   Вызывает cost.Add(DiffData<float>(residuals2D), 1.0f, tag)
```

<a id="sym-497210"></a>

## __anon849f52d80111::AddViewport2DVertexConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 730 · function

```
void __anon849f52d80111::AddViewport2DVertexConstraints(Cost<float> & cost,const DiffDataMatrix<float,3,-1> & vertices,const Eigen::Matrix4f & projectionMatrix,const std::vector<Constraint2D> & constraints2D,const Eigen::VectorXf & vertexMask,float weight,int maxVertexIndex=-1,const std::string & tag="constraints_2d_vertices")
```

AST · строки 730–824

```
740 Объявляет — const int numVertices = static_cast<int>(vertices.Cols());
741 Объявляет — const int vertexLimit = (maxVertexIndex >= 0) ? maxVertexIndex : numVertices;
743 Объявляет — int numVertexConstraints = 0;
744 Перебор — for (const auto& c : constraints2D)
746   Если (!c.isJoint && c.index >= 0 && c.index < vertexLimit)
748     Операция — ++numVertexConstraints
751 Если (numVertexConstraints == 0)
753   Завершает вызов без значения
756 Объявляет — Eigen::VectorXf residuals2D(numVertexConstraints * 2);
757 Объявляет — std::shared_ptr<Eigen::Matrix<float, -1, -1, Eigen::RowMajor>> jacobian2D;
759 Объявляет — const bool hasVertexJacobian = vertices.HasJacobian();
760 Объявляет — const int numParams = hasVertexJacobian ? vertices.Jacobian().Cols() : 0;
761 Записывает в jacobian2D значение std::make_shared<Eigen::Matrix<float, -1, -1, Eigen::RowMajor>>( numVertexConstraints * 2, numParams)
763 Вызывает jacobian2D->setZero()
765 Объявляет — int constraintIdx = 0;
766 Перебор — for (const auto& c : constraints2D)
768   Если (c.isJoint || c.index < 0 || c.index >= vertexLimit)
770     Переходит к следующей итерации — continue;
773   Объявляет — const Eigen::Vector3f pos3D = vertices.Matrix().col(c.index);
774   Объявляет — const Eigen::Vector4f clipPos = projectionMatrix * Eigen::Vector4f(pos3D.x(), pos3D.y(), pos3D.z(), 1.0f);
775   Объявляет — const float w = clipPos.w();
776   Если (w <= 0.0f)
778     Вызывает residuals2D.segment<2>(constraintIdx * 2).setZero()
779     Операция — ++constraintIdx
780     Переходит к следующей итерации — continue;
783   Объявляет — const Eigen::Vector2f screenPos(clipPos.x() / w, clipPos.y() / w);
784   Объявляет — float constraintWeight = c.weight * weight;
785   Если (vertexMask.size() > 0 && c.index < static_cast<int>(vertexMask.size()))
787     Обновляет constraintWeight операцией *= с vertexMask[c.index]
789   Записывает в residuals2D.segment<2>(constraintIdx * 2) значение constraintWeight * (screenPos - c.screenPosition)
791   Если (hasVertexJacobian)
793     Объявляет — const float w2 = w * w;
794     Объявляет — Eigen::Matrix<float, 2, 3> dScreen_dPos3D;
795     Записывает в dScreen_dPos3D.row(0) значение (projectionMatrix.row(0).head<3>() * w - clipPos.x() * projectionMatrix.row(3).head<3>()) / w2
796     Записывает в dScreen_dPos3D.row(1) значение (projectionMatrix.row(1).head<3>() * w - clipPos.y() * projectionMatrix.row(3).head<3>()) / w2
798     Объявляет — const int baseRow = c.index * 3;
799     Объявляет — Eigen::Matrix<float, 3, -1> dPos3D_dParams(3, numParams);
800     Цикл — for (int r = 0; r < 3; ++r)
802       Объявляет — const Eigen::SparseVector<float> row = vertices.Jacobian().Row(baseRow + r);
803       Вызывает dPos3D_dParams.row(r).setZero()
804       Цикл — for (Eigen::SparseVector<float>::InnerIterator it(row); it; ++it)
806         Записывает в dPos3D_dParams(r, static_cast<int>(it.index())) значение it.value()
810     Записывает в jacobian2D->row(constraintIdx * 2 + 0) значение constraintWeight * (dScreen_dPos3D.row(0) * dPos3D_dParams)
811     Записывает в jacobian2D->row(constraintIdx * 2 + 1) значение constraintWeight * (dScreen_dPos3D.row(1) * dPos3D_dParams)
813   Операция — ++constraintIdx
816 Если (jacobian2D)
818   Вызывает cost.Add(DiffData<float>(residuals2D, std::make_shared<DenseJacobian<float>>(jacobian2D, 0)), 1.0f, tag)
820 Иначе
822   Вызывает cost.Add(DiffData<float>(residuals2D), 1.0f, tag)
```

<a id="sym-497211"></a>

## __anon849f52d80111::AddViewport2DConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 826 · function

```
void __anon849f52d80111::AddViewport2DConstraints(Cost<float> & cost,const DiffDataMatrix<float,3,-1> & vertices,const std::vector<Eigen::Transform<float,3,Eigen::Affine>> * worldMatrices,const Eigen::Matrix<float,-1,-1,Eigen::RowMajor> * worldMatricesJacobian,const std::vector<ViewportConstraints2D> & viewportConstraints2D,const Eigen::VectorXf & vertexMask,const Eigen::VectorXf & jointMask,float weight,int maxVertexIndex=-1)
```

AST · строки 826–860

```
837 Цикл — for (size_t viewportIdx = 0; viewportIdx < viewportConstraints2D.size(); ++viewportIdx)
839   Объявляет — const auto& [projectionMatrix, constraints2D] = viewportConstraints2D[viewportIdx];
840   Если (constraints2D.empty() || projectionMatrix.isIdentity())
842     Переходит к следующей итерации — continue;
845   Объявляет — const std::string viewportSuffix = "_v" + std::to_string(viewportIdx);
847   Если (worldMatrices && worldMatricesJacobian)
849     Вызывает AddViewport2DJointConstraints( cost, *worldMatrices, *worldMatricesJacobian, projectionMatrix, constraints2D, jointMask, weight, "constraints_2d_joints" + viewportSuffix)
855   Вызывает AddViewport2DVertexConstraints( cost, vertices, projectionMatrix, constraints2D, vertexMask, weight, maxVertexIndex, "constraints_2d_vertices" + viewportSuffix)
```

<a id="sym-497212"></a>

## __anon849f52d80111::AddLandmark2DConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 862 · function

```
void __anon849f52d80111::AddLandmark2DConstraints(Cost<float> & cost,const DiffDataMatrix<float,3,-1> & vertices,const Eigen::Matrix<float,3,-1> & normals,const LandmarkConstraints2D<float> * landmarkConstraints,float weight)
```

AST · строки 862–877

```
869 Если (!landmarkConstraints || weight <= 0.0f)
871   Завершает вызов без значения
873 Объявляет — Cost<float> lmCost = landmarkConstraints->Evaluate(vertices, normals);
874 Объявляет — const int numResiduals = lmCost.Value().size();
875 Объявляет — const float normalizedWeight = (numResiduals > 0) ? weight / std::sqrt(static_cast<float>(numResiduals)) : weight;
876 Вызывает cost.Add(std::move(lmCost), normalizedWeight, true)
```

<a id="sym-497213"></a>

## __anon849f52d80111::UpdateLandmarkConstraintsConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 879 · function

```
void __anon849f52d80111::UpdateLandmarkConstraintsConfig(LandmarkConstraints2D<float> * landmarkConstraints,const BodySolveConfiguration & options)
```

AST · строки 879–889

```
881 Если (landmarkConstraints)
883   Объявляет — Configuration currentConfig = landmarkConstraints->GetConfiguration();
884   Записывает в currentConfig["landmarksWeight"] значение options.body["landmark2D"].Value<float>()
885   Записывает в currentConfig["innerLipWeight"] значение 0.0f
886   Записывает в currentConfig["curveResampling"] значение options.body["curveResampling"].Value<int>()
887   Вызывает landmarkConstraints->SetConfiguration(currentConfig)
```

<a id="sym-497214"></a>

## __anon849f52d80111::LoadWeightSchedule

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 891 · function

```
WeightSchedule __anon849f52d80111::LoadWeightSchedule(const Configuration & cfg,const std::string & prefix)
```

AST · строки 891–899

```
893 Объявляет — WeightSchedule s;
894 Записывает в s.start значение cfg[prefix].Value<float>()
895 Записывает в s.end значение cfg[prefix + "End"].Value<float>()
896 Записывает в s.curve значение static_cast<ScheduleCurve>(cfg[prefix + "Curve"].Value<int>())
897 Если (s.curve == ScheduleCurve::Static)
897   Записывает в s.end значение s.start
898 Возвращает s
```

<a id="sym-497215"></a>

## __anon849f52d80111::ScaleVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 903 · function

```
Eigen::Matrix<float,3,-1> __anon849f52d80111::ScaleVertices(const Eigen::Matrix<float,3,-1> & vertices,float scale)
```

AST · строки 903–912

```
905 Объявляет — Eigen::Matrix<float, 3, -1> scaledVertices = vertices;
907 Если (std::abs(scale - 1.0f) >= scaleTolerence)
909   Обновляет scaledVertices операцией *= с scale
911 Возвращает scaledVertices
```

<a id="sym-497216"></a>

## __anon849f52d80111::ScaleVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 914 · function

```
DiffDataMatrix<float,3,-1> __anon849f52d80111::ScaleVertices(const DiffDataMatrix<float,3,-1> & vertices,float scale)
```

AST · строки 914–934

```
916 Если (std::abs(scale - 1.0f) < scaleTolerence)
918   Возвращает DiffDataMatrix<float, 3, -1>(vertices.Rows(), vertices.Cols(), vertices.Clone())
921 Если (vertices.HasJacobian())
922   Возвращает DiffDataMatrix<float, 3, -1>( vertices.Rows(), vertices.Cols(), DiffData<float>(scale * vertices.Value(), vertices.Jacobian().Scale(scale)) )
927 Иначе
928   Возвращает DiffDataMatrix<float, 3, -1>( vertices.Rows(), vertices.Cols(), DiffData<float>(scale * vertices.Value()) )
```

<a id="sym-497217"></a>

## __anon849f52d80111::ScaleVerticesDiff

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 938 · function

```
DiffDataMatrix<float,3,-1> __anon849f52d80111::ScaleVerticesDiff(const DiffDataMatrix<float,3,-1> & vertices,const DiffData<float> & scaleDiff)
```

AST · строки 938–979

```
942 Объявляет — const float s = scaleDiff.Value()[0];
943 Объявляет — const Eigen::VectorXf scaledValue = s * vertices.Value();
944 Объявляет — const int numRows = static_cast<int>(vertices.Value().size());
946 Если (!vertices.HasJacobian() && !scaleDiff.HasJacobian())
948   Возвращает DiffDataMatrix<float, 3, -1>(vertices.Rows(), vertices.Cols(), DiffData<float>(scaledValue))
952 Объявляет — const int totalCols = std::max( vertices.HasJacobian() ? vertices.Jacobian().Cols() : 0, scaleDiff.HasJacobian() ? scaleDiff.Jacobian().Cols() : 0);
956 Объявляет — auto denseJ = std::make_shared<Eigen::Matrix<float, -1, -1, Eigen::RowMajor>>(numRows, totalCols);
957 Вызывает denseJ->setZero()
960 Если (vertices.HasJacobian())
962   Объявляет — const auto& vJ = vertices.Jacobian();
963   Объявляет — const int startCol = vJ.StartCol();
964   Объявляет — const int numCols = vJ.Cols() - startCol;
965   Объявляет — Eigen::Matrix<float, -1, -1, Eigen::RowMajor> vJDense(numRows, numCols);
966   Вызывает vJ.CopyToDenseMatrix(vJDense)
967   Записывает в denseJ->block(0, startCol, numRows, numCols) значение s * vJDense
971 Если (scaleDiff.HasJacobian())
973   Объявляет — const int scaleCol = scaleDiff.Jacobian().StartCol();
974   Обновляет denseJ->col(scaleCol) операцией += с vertices.Value()
977 Возвращает DiffDataMatrix<float, 3, -1>(vertices.Rows(), vertices.Cols(), DiffData<float>(scaledValue, std::make_shared<DenseJacobian<float>>(denseJ, 0)))
```

<a id="sym-497218"></a>

## __anon849f52d80111::ScaleJointMatrices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 981 · function

```
void __anon849f52d80111::ScaleJointMatrices(std::vector<Eigen::Transform<float,3,Eigen::Affine>> & jointMatrices,float scale)
```

AST · строки 981–992

```
983 Если (std::abs(scale - 1.0f) < scaleTolerence)
985   Завершает вызов без значения
988 Цикл — for (int i = 0; i < jointMatrices.size(); i++)
990   Обновляет jointMatrices[i].translation() операцией *= с scale
```

<a id="sym-497219"></a>

## __anon849f52d80111::ScaleJointMatrices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 994 · function

```
void __anon849f52d80111::ScaleJointMatrices(std::vector<Eigen::Transform<float,3,Eigen::Affine>> & jointMatrices,Eigen::Matrix<float,-1,-1,Eigen::RowMajor> & jointMatricesJacobian,float scale)
```

AST · строки 994–1016

```
996 Если (std::abs(scale - 1.0f) < scaleTolerence)
997   Завершает вызов без значения
1000 Перебор — for (auto& mat : jointMatrices)
1002   Обновляет mat.translation() операцией *= с scale
1005 Объявляет — const int numJoints = static_cast<int>(jointMatrices.size());
1006 Цикл — for (int jointIndex = 0; jointIndex < numJoints; ++jointIndex)
1008   Объявляет — const int baseRow = jointIndex * 12;
1009   Если (jointMatricesJacobian.rows() >= baseRow + 12)
1011     Обновляет jointMatricesJacobian.row(baseRow + 9) операцией *= с scale
1012     Обновляет jointMatricesJacobian.row(baseRow + 10) операцией *= с scale
1013     Обновляет jointMatricesJacobian.row(baseRow + 11) операцией *= с scale
```

<a id="sym-497220"></a>

## __anon849f52d80111::ScaleJointMatricesDiff

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1020 · function

```
void __anon849f52d80111::ScaleJointMatricesDiff(std::vector<Eigen::Transform<float,3,Eigen::Affine>> & jointMatrices,Eigen::Matrix<float,-1,-1,Eigen::RowMajor> & jointMatricesJacobian,const DiffData<float> & scaleDiff)
```

AST · строки 1020–1065

```
1025 Объявляет — const float s = scaleDiff.Value()[0];
1028 Объявляет — int scaleCol = -1;
1029 Если (scaleDiff.HasJacobian())
1031   Записывает в scaleCol значение scaleDiff.Jacobian().StartCol()
1032   Объявляет — const int requiredCols = scaleCol + 1;
1033   Если (jointMatricesJacobian.cols() < requiredCols)
1035     Вызывает jointMatricesJacobian.conservativeResize(Eigen::NoChange, requiredCols)
1036     Вызывает jointMatricesJacobian.rightCols(requiredCols - jointMatricesJacobian.cols() + (requiredCols - jointMatricesJacobian.cols())).setZero()
1040 Объявляет — const int numJoints = static_cast<int>(jointMatrices.size());
1041 Цикл — for (int jointIndex = 0; jointIndex < numJoints; ++jointIndex)
1043   Объявляет — const int baseRow = jointIndex * 12;
1046   Если (scaleCol >= 0 && jointMatricesJacobian.rows() >= baseRow + 12)
1048     Объявляет — const auto& t = jointMatrices[jointIndex].translation();
1049     Записывает в jointMatricesJacobian(baseRow + 9, scaleCol) значение t.x()
1050     Записывает в jointMatricesJacobian(baseRow + 10, scaleCol) значение t.y()
1051     Записывает в jointMatricesJacobian(baseRow + 11, scaleCol) значение t.z()
1055   Обновляет jointMatrices[jointIndex].translation() операцией *= с s
1058   Если (jointMatricesJacobian.rows() >= baseRow + 12)
1061     Объявляет — const int poseCols = scaleCol >= 0 ? scaleCol : static_cast<int>(jointMatricesJacobian.cols());
1062     Обновляет jointMatricesJacobian.block(baseRow + 9, 0, 3, poseCols) операцией *= с s
```

<a id="sym-497221"></a>

## BodyShapeEditor::ComputeCameraFromLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1069 · function

```
Camera<float> BodyShapeEditor::ComputeCameraFromLandmarks(const std::vector<Eigen::Vector3f> & positions,int imageWidth,int imageHeight)
```

AST · строки 1069–1072

```
1071 Возвращает ComputeCameraFromLandmarksEx(positions, imageWidth, imageHeight).camera
```

<a id="sym-497222"></a>

## BodyShapeEditor::ComputeCameraFromLandmarksEx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1074 · function

```
BodyShapeEditor::FacePlaneResult BodyShapeEditor::ComputeCameraFromLandmarksEx(const std::vector<Eigen::Vector3f> & positions,int imageWidth,int imageHeight)
```

AST · строки 1074–1124

```
1076 Объявляет — FacePlaneResult result;
1077 Записывает в result.positions значение positions
1079 Если (positions.size() < 3)
1080   Возвращает result
1082 Перебор — for (const auto& p : positions)
1082   Обновляет result.centroid операцией += с p
1083 Обновляет result.centroid операцией /= с static_cast<float>(positions.size())
1085 Объявляет — Eigen::Matrix3f cov = Eigen::Matrix3f::Zero();
1086 Перебор — for (const auto& p : positions)
1088   Объявляет — Eigen::Vector3f d = p - result.centroid;
1089   Обновляет cov операцией += с d * d.transpose()
1091 Объявляет — Eigen::SelfAdjointEigenSolver<Eigen::Matrix3f> solver(cov);
1092 Записывает в result.normal значение solver.eigenvectors().col(0)
1093 Если (result.normal.z() < 0)
1093   Записывает в result.normal значение -result.normal
1095 Перебор — for (const auto& p : positions)
1096   Записывает в result.radius значение std::max(result.radius, (p - result.centroid).norm())
1098 Объявляет — const float fovY = 30.0f * 3.14159265f / 180.0f;
1099 Объявляет — const float distance = (result.radius * 1.5f) / std::tan(fovY * 0.5f);
1101 Объявляет — Eigen::Vector3f camPos = result.centroid + result.normal * distance;
1102 Объявляет — Eigen::Vector3f forward = (result.centroid - camPos).normalized();
1103 Объявляет — Eigen::Vector3f worldUp(0, 1, 0);
1104 Объявляет — Eigen::Vector3f right = forward.cross(worldUp).normalized();
1105 Если (right.norm() < 0.001f)
1105   Записывает в worldUp значение Eigen::Vector3f(0, 0, 1)
1105   Записывает в right значение forward.cross(worldUp).normalized()
1106 Объявляет — Eigen::Vector3f up = right.cross(forward).normalized();
1108 Объявляет — Eigen::Matrix3f R;
1109 Записывает в R.row(0) значение right
1110 Записывает в R.row(1) значение -up
1111 Записывает в R.row(2) значение forward
1113 Объявляет — Affine<float, 3, 3> extrinsics;
1114 Вызывает extrinsics.SetLinear(R)
1115 Вызывает extrinsics.SetTranslation(-R * camPos)
1117 Вызывает result.camera.SetExtrinsics(extrinsics)
1118 Объявляет — const float fx = static_cast<float>(imageHeight) / (2.0f * std::tan(fovY * 0.5f));
1119 Вызывает result.camera.SetIntrinsics(Eigen::Matrix3f{{fx, 0, imageWidth * 0.5f}, {0, fx, imageHeight * 0.5f}, {0, 0, 1}})
1120 Вызывает result.camera.SetWidth(imageWidth)
1121 Вызывает result.camera.SetHeight(imageHeight)
1122 Записывает в result.valid значение true
1123 Возвращает result
```

<a id="sym-497223"></a>

## BodyShapeEditor::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1174 · function

```
BodyShapeEditor::State::State()
```

Границы Ctags · строки 1174–1177

```
1176 Пустое тело функции.
```

<a id="sym-497224"></a>

## BodyShapeEditor::State::~State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1179 · function

```
BodyShapeEditor::State::~State()
```

Границы Ctags · строки 1179–1181

```
1180 Пустое тело функции.
```

<a id="sym-497225"></a>

## BodyShapeEditor::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1183 · function

```
BodyShapeEditor::State::State(const State & other)
```

Границы Ctags · строки 1183–1186

```
1185 Пустое тело функции.
```

<a id="sym-497226"></a>

## BodyShapeEditor::State::SetSymmetry

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1188 · function

```
void BodyShapeEditor::State::SetSymmetry(const bool sym)
```

Выполняет присваивание m->UseSymmetry из sym. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1188–1188

```
1188 Записывает в m->UseSymmetry значение sym
```

<a id="sym-497227"></a>

## BodyShapeEditor::State::GetSymmetric

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1189 · function

```
bool BodyShapeEditor::State::GetSymmetric() const
```

Границы Ctags · строки 1189–1189

```
1189 Возвращает m->UseSymmetry
```

<a id="sym-497228"></a>

## BodyShapeEditor::State::GetSemanticWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1190 · function

```
float BodyShapeEditor::State::GetSemanticWeight()
```

Границы Ctags · строки 1190–1190

```
1190 Возвращает m->SemanticWeight
```

<a id="sym-497229"></a>

## BodyShapeEditor::State::SetSemanticWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1191 · function

```
void BodyShapeEditor::State::SetSemanticWeight(float weight)
```

Выполняет присваивание m->SemanticWeight из weight. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1191–1191

```
1191 Записывает в m->SemanticWeight значение weight
```

<a id="sym-497230"></a>

## BodyShapeEditor::State::GetApplyFloorOffset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1192 · function

```
bool BodyShapeEditor::State::GetApplyFloorOffset() const
```

Границы Ctags · строки 1192–1192

```
1192 Возвращает m->FloorOffsetApplied
```

<a id="sym-497231"></a>

## BodyShapeEditor::State::SetApplyFloorOffset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1193 · function

```
void BodyShapeEditor::State::SetApplyFloorOffset(bool floorOffset)
```

Выполняет присваивание m->FloorOffsetApplied из floorOffset. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1193–1193

```
1193 Записывает в m->FloorOffsetApplied значение floorOffset
```

<a id="sym-497232"></a>

## BodyShapeEditor::State::SetVertexInfluenceWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1194 · function

```
void BodyShapeEditor::State::SetVertexInfluenceWeights(const SparseMatrix<float> & vertexInfluenceWeights)
```

Выполняет присваивание m->CustomSkinning из vertexInfluenceWeights. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1194–1194

```
1194 Записывает в m->CustomSkinning значение vertexInfluenceWeights
```

<a id="sym-497233"></a>

## BodyShapeEditor::State::VertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1195 · function

```
float BodyShapeEditor::State::VertexDeltaScale() const
```

Границы Ctags · строки 1195–1195

```
1195 Возвращает m->VertexDeltaScale
```

<a id="sym-497234"></a>

## BodyShapeEditor::State::SetVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1196 · function

```
void BodyShapeEditor::State::SetVertexDeltaScale(float VertexDeltaScale)
```

Выполняет присваивание m->VertexDeltaScale из VertexDeltaScale. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1196–1196

```
1196 Записывает в m->VertexDeltaScale значение VertexDeltaScale
```

<a id="sym-497235"></a>

## BodyShapeEditor::State::GetEvaluatePose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1197 · function

```
bool BodyShapeEditor::State::GetEvaluatePose() const
```

Границы Ctags · строки 1197–1197

```
1197 Возвращает m->EvaluatePose
```

<a id="sym-497236"></a>

## BodyShapeEditor::State::SetGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1200 · function

```
void BodyShapeEditor::State::SetGuiControls(const Eigen::VectorXf & guiControls)
```

Выполняет присваивание m->GuiControls из guiControls. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1200–1200

```
1200 Записывает в m->GuiControls значение guiControls
```

<a id="sym-497237"></a>

## BodyShapeEditor::State::GetGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1201 · function

```
const Eigen::VectorXf & BodyShapeEditor::State::GetGuiControls() const
```

Границы Ctags · строки 1201–1201

```
1201 Возвращает m->GuiControls
```

<a id="sym-497238"></a>

## BodyShapeEditor::State::GetRawControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1202 · function

```
const Eigen::VectorXf & BodyShapeEditor::State::GetRawControls() const
```

Границы Ctags · строки 1202–1202

```
1202 Возвращает m->RawControls
```

<a id="sym-497239"></a>

## BodyShapeEditor::State::GetUniformScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1204 · function

```
float BodyShapeEditor::State::GetUniformScale() const
```

Границы Ctags · строки 1204–1204

```
1204 Возвращает m->ScaleFactor
```

<a id="sym-497240"></a>

## BodyShapeEditor::State::SetUniformScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1205 · function

```
void BodyShapeEditor::State::SetUniformScale(float scale)
```

Выполняет присваивание m->ScaleFactor из scale. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1205–1205

```
1205 Записывает в m->ScaleFactor значение scale
```

<a id="sym-497241"></a>

## BodyShapeEditor::State::SetLockedControlIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1207 · function

```
void BodyShapeEditor::State::SetLockedControlIndices(const std::vector<int> & indices)
```

Выполняет присваивание m->LockedControlIndices из indices. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1207–1210

```
1209 Записывает в m->LockedControlIndices значение indices
```

<a id="sym-497242"></a>

## BodyShapeEditor::State::ClearLockedControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1212 · function

```
void BodyShapeEditor::State::ClearLockedControls()
```

Передаёт управление m->LockedControlIndices.clear без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1212–1215

```
1214 Вызывает m->LockedControlIndices.clear()
```

<a id="sym-497243"></a>

## BodyShapeEditor::State::GetLockedControlIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1217 · function

```
const std::vector<int> & BodyShapeEditor::State::GetLockedControlIndices() const
```

Границы Ctags · строки 1217–1217

```
1217 Возвращает m->LockedControlIndices
```

<a id="sym-497244"></a>

## BodyShapeEditor::State::GetFaceState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1219 · function

```
PatchBlendModel<float>::State * BodyShapeEditor::State::GetFaceState()
```

Границы Ctags · строки 1219–1219

```
1219 Возвращает m->faceState ? &*m->faceState : nullptr
```

<a id="sym-497245"></a>

## BodyShapeEditor::State::GetFaceState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1220 · function

```
const PatchBlendModel<float>::State * BodyShapeEditor::State::GetFaceState() const
```

Границы Ctags · строки 1220–1220

```
1220 Возвращает m->faceState ? &*m->faceState : nullptr
```

<a id="sym-497246"></a>

## BodyShapeEditor::State::GetFaceBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1222 · function

```
float BodyShapeEditor::State::GetFaceBlend() const
```

Границы Ctags · строки 1222–1222

```
1222 Возвращает m->faceBlend
```

<a id="sym-497247"></a>

## BodyShapeEditor::State::SetFaceBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1223 · function

```
void BodyShapeEditor::State::SetFaceBlend(float blend)
```

Границы Ctags · строки 1223–1223

```
1223 Записывает в m->faceBlend значение std::clamp(blend, 0.0f, 1.0f)
```

<a id="sym-497248"></a>

## BodyShapeEditor::State::GetPoseBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1225 · function

```
float BodyShapeEditor::State::GetPoseBlend() const
```

Границы Ctags · строки 1225–1225

```
1225 Возвращает m->poseBlend
```

<a id="sym-497249"></a>

## BodyShapeEditor::State::SetPoseBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1226 · function

```
void BodyShapeEditor::State::SetPoseBlend(float blend)
```

Границы Ctags · строки 1226–1226

```
1226 Записывает в m->poseBlend значение std::clamp(blend, 0.0f, 1.0f)
```

<a id="sym-497250"></a>

## BodyShapeEditor::State::GetSeamBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1228 · function

```
float BodyShapeEditor::State::GetSeamBlend() const
```

Границы Ctags · строки 1228–1228

```
1228 Возвращает m->seamBlend
```

<a id="sym-497251"></a>

## BodyShapeEditor::State::SetSeamBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1229 · function

```
void BodyShapeEditor::State::SetSeamBlend(float blend)
```

Границы Ctags · строки 1229–1229

```
1229 Записывает в m->seamBlend значение std::clamp(blend, 0.0f, 1.0f)
```

<a id="sym-497252"></a>

## BodyShapeEditor::State::GetVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1231 · function

```
const Eigen::Matrix<float,3,-1> & BodyShapeEditor::State::GetVertexDeltas() const
```

Границы Ctags · строки 1231–1231

```
1231 Возвращает m->VertexDeltas
```

<a id="sym-497253"></a>

## BodyShapeEditor::State::SetVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1232 · function

```
void BodyShapeEditor::State::SetVertexDeltas(const Eigen::Matrix<float,3,-1> & vertexDeltas)
```

Выполняет присваивание m->VertexDeltas из vertexDeltas. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1232–1232

```
1232 Записывает в m->VertexDeltas значение vertexDeltas
```

<a id="sym-497254"></a>

## BodyShapeEditor::State::GetBodySeamDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1233 · function

```
const Eigen::Matrix<float,3,-1> & BodyShapeEditor::State::GetBodySeamDelta() const
```

Границы Ctags · строки 1233–1233

```
1233 Возвращает m->BodySeamDelta
```

<a id="sym-497255"></a>

## BodyShapeEditor::State::SetBodySeamDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1234 · function

```
void BodyShapeEditor::State::SetBodySeamDelta(const Eigen::Matrix<float,3,-1> & delta)
```

Выполняет присваивание m->BodySeamDelta из delta. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1234–1234

```
1234 Записывает в m->BodySeamDelta значение delta
```

<a id="sym-497256"></a>

## BodyShapeEditor::State::GetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1236 · function

```
const Mesh<float> & BodyShapeEditor::State::GetMesh(int lod) const
```

Границы Ctags · строки 1236–1239

```
1238 Возвращает m->RigMeshes[static_cast<size_t>(lod)]
```

<a id="sym-497257"></a>

## BodyShapeEditor::State::GetJointBindMatrices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1241 · function

```
const std::vector<Eigen::Transform<float,3,Eigen::Affine>> & BodyShapeEditor::State::GetJointBindMatrices() const
```

Границы Ctags · строки 1241–1244

```
1243 Возвращает m->JointBindMatrices
```

<a id="sym-497258"></a>

## BodyShapeEditor::State::GetWorldMatrices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1246 · function

```
const std::vector<Eigen::Transform<float,3,Eigen::Affine>> & BodyShapeEditor::State::GetWorldMatrices() const
```

Границы Ctags · строки 1246–1249

```
1248 Возвращает m->WorldMatrices
```

<a id="sym-497259"></a>

## BodyShapeEditor::State::GetNamedConstraintMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1251 · function

```
const Eigen::VectorXf & BodyShapeEditor::State::GetNamedConstraintMeasurements() const
```

Границы Ctags · строки 1251–1259

```
1253 Если (m->ConstraintMeasurements.size() == 0)
1255   Записывает в m->ConstraintMeasurements значение BodyMeasurement::GetBodyMeasurements(m->Constraints, m->RigMeshes[0].Vertices(), m->RawControls)
1258 Возвращает m->ConstraintMeasurements
```

<a id="sym-497260"></a>

## BodyShapeEditor::State::GetContourVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1261 · function

```
Eigen::Matrix3Xf BodyShapeEditor::State::GetContourVertices(int ConstraintIndex) const
```

Границы Ctags · строки 1261–1268

```
1263 Если (m->Constraints.size() <= ConstraintIndex)
1265   Вызывает CARBON_CRITICAL("Invalid ConstraintIndex")
1267 Возвращает m->Constraints[ConstraintIndex].GetMeasurementPoints()
```

<a id="sym-497261"></a>

## BodyShapeEditor::State::GetContourDebugVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1270 · function

```
Eigen::Matrix3Xf BodyShapeEditor::State::GetContourDebugVertices(int ConstraintIndex) const
```

Границы Ctags · строки 1270–1277

```
1272 Если (m->Constraints.size() <= ConstraintIndex)
1274   Вызывает CARBON_CRITICAL("Invalid ConstraintIndex")
1276 Возвращает m->Constraints[ConstraintIndex].GetMeasurementDebugPoints(m->RigMeshes[0].Vertices())
```

<a id="sym-497262"></a>

## BodyShapeEditor::State::Reset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1279 · function

```
void BodyShapeEditor::State::Reset()
```

Границы Ctags · строки 1279–1289

```
1281 Вызывает m->RawControls.setZero()
1282 Вызывает m->VertexDeltas.setZero()
1283 Вызывает m->BodySeamDelta.resize(0, 0)
1284 Вызывает m->GuiControls.setZero()
1285 Вызывает m->TargetMeasurements.clear()
1286 Записывает в m->VertexDeltaScale значение 1.0f
1287 Вызывает m->GuiControlsPrior.setZero()
1288 Вызывает m->faceState.reset()
```

<a id="sym-497263"></a>

## BodyShapeEditor::State::GetConstraintNum

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1291 · function

```
int BodyShapeEditor::State::GetConstraintNum() const
```

Границы Ctags · строки 1291–1294

```
1293 Возвращает static_cast<int>(m->Constraints.size())
```

<a id="sym-497264"></a>

## BodyShapeEditor::State::GetConstraintName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1296 · function

```
const std::string & BodyShapeEditor::State::GetConstraintName(int ConstraintIndex) const
```

Границы Ctags · строки 1296–1303

```
1298 Если (m->Constraints.size() <= ConstraintIndex)
1300   Вызывает CARBON_CRITICAL("Invalid ConstraintIndex")
1302 Возвращает m->Constraints[ConstraintIndex].GetName()
```

<a id="sym-497265"></a>

## BodyShapeEditor::State::GetConstraintTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1305 · function

```
bool BodyShapeEditor::State::GetConstraintTarget(int ConstraintIndex,float & OutTarget) const
```

Границы Ctags · строки 1305–1324

```
1307 Объявляет — auto it = std::find_if(m->TargetMeasurements.begin(), m->TargetMeasurements.end(), [ConstraintIndex](const std::pair<int, float>& el) { return el.first == ConstraintIndex; });
1313 Если (it != m->TargetMeasurements.end())
1315   Записывает в OutTarget значение it->second
1316   Если (ConstraintIndex < m->Constraints.size() && m->Constraints[ConstraintIndex].GetType() != BodyMeasurement::Semantic && m->ScaleFactor != 0.f)
1318     Записывает в OutTarget значение it->second * m->ScaleFactor
1320   Возвращает true
1323 Возвращает false
```

<a id="sym-497266"></a>

## BodyShapeEditor::State::GetConstraintTarget::__anon849f52d80702

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1309 · function

```
BodyShapeEditor::State::GetConstraintTarget::__anon849f52d80702(const std::pair<int, float>& el)
```

Лямбда AST · строки 1309–1311

```
1308 Захват лямбды — [ConstraintIndex]
1310 Возвращает el.first == ConstraintIndex
```

<a id="sym-497267"></a>

## BodyShapeEditor::State::SetConstraintTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1326 · function

```
void BodyShapeEditor::State::SetConstraintTarget(int ConstraintIndex,float Target)
```

Границы Ctags · строки 1326–1356

```
1328 Если (m->Constraints.size() <= ConstraintIndex)
1330   Вызывает CARBON_CRITICAL("Invalid ConstraintIndex")
1334 Объявляет — float scaledTarget = Target;
1335 Если (ConstraintIndex < m->Constraints.size() && m->Constraints[ConstraintIndex].GetType() != BodyMeasurement::Semantic && m->ScaleFactor != 0.f)
1337   Записывает в scaledTarget значение Target / m->ScaleFactor
1340 Объявляет — std::pair<int, float> TargetMeasurement { ConstraintIndex, scaledTarget };
1341 Объявляет — auto it = std::lower_bound(m->TargetMeasurements.begin(), m->TargetMeasurements.end(), TargetMeasurement, [](const std::pair<int, float>& elA, const std::pair<int, float>& elB) { return elA.first < elB.first; });
1347 Если (it != m->TargetMeasurements.end())
1349   Если (it->first == ConstraintIndex)
1351     Записывает в it->second значение scaledTarget
1352     Завершает вызов без значения
1355 Вызывает m->TargetMeasurements.insert(it, TargetMeasurement)
```

<a id="sym-497268"></a>

## BodyShapeEditor::State::SetConstraintTarget::__anon849f52d80802

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1343 · function

```
BodyShapeEditor::State::SetConstraintTarget::__anon849f52d80802(const std::pair<int, float>& elA, const std::pair<int, float>& elB)
```

Лямбда AST · строки 1343–1345

```
1342 Захват лямбды — []
1344 Возвращает elA.first < elB.first
```

<a id="sym-497269"></a>

## BodyShapeEditor::State::RemoveConstraintTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1358 · function

```
void BodyShapeEditor::State::RemoveConstraintTarget(int ConstraintIndex)
```

Границы Ctags · строки 1358–1374

```
1360 Если (m->Constraints.size() <= ConstraintIndex)
1362   Вызывает CARBON_CRITICAL("Invalid ConstraintIndex")
1364 Объявляет — auto it = std::find_if(m->TargetMeasurements.begin(), m->TargetMeasurements.end(), [ConstraintIndex](const std::pair<int, float>& el) { return el.first == ConstraintIndex; });
1370 Если (it != m->TargetMeasurements.end())
1372   Вызывает m->TargetMeasurements.erase(it)
```

<a id="sym-497270"></a>

## BodyShapeEditor::State::RemoveConstraintTarget::__anon849f52d80902

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1366 · function

```
BodyShapeEditor::State::RemoveConstraintTarget::__anon849f52d80902(const std::pair<int, float>& el)
```

Лямбда AST · строки 1366–1368

```
1365 Захват лямбды — [ConstraintIndex]
1367 Возвращает el.first == ConstraintIndex
```

<a id="sym-497271"></a>

## BodyShapeEditor::Private::CalculateCombinedLods

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1463 · prototype

```
void BodyShapeEditor::Private::CalculateCombinedLods(BodyShapeEditor::State & state) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497294)

<a id="sym-497272"></a>

## BodyShapeEditor::Private::CalcNeckSeamSkinningWeightsSnapConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1469 · prototype

```
SnapConfig<float> BodyShapeEditor::Private::CalcNeckSeamSkinningWeightsSnapConfig(int lod) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497387)

Комментарий исходника

```
! calculate the skinning weight snap config for the specified lod
```

<a id="sym-497273"></a>

## BodyShapeEditor::Private::SetMinMaxMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1477 · prototype

```
void BodyShapeEditor::Private::SetMinMaxMeasurements(const State & State)
```

[Разбор связанной реализации](symbols-0498.md#sym-497359)

<a id="sym-497274"></a>

## BodyShapeEditor::Private::ScaleMinMaxMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1478 · prototype

```
void BodyShapeEditor::Private::ScaleMinMaxMeasurements(const State & State)
```

[Разбор связанной реализации](symbols-0498.md#sym-497361)

<a id="sym-497275"></a>

## BodyShapeEditor::~BodyShapeEditor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1481 · function

```
BodyShapeEditor::~BodyShapeEditor()
```

AST · строки 1481–1484

```
1483 Операция — delete m
```

<a id="sym-497276"></a>

## BodyShapeEditor::BodyShapeEditor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1486 · function

```
BodyShapeEditor::BodyShapeEditor()
```

AST · строки 1486–1489

```
1487 Инициализирует — : m { new Private() }
1488 Пустое тело функции.
```

<a id="sym-497277"></a>

## BodyShapeEditor::GetNumLOD0MeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1491 · function

```
int BodyShapeEditor::GetNumLOD0MeshVertices(bool bInCombined) const
```

AST · строки 1491–1501

```
1493 Если (bInCombined)
1495   Возвращает m->rigGeometry->GetMesh(0).NumVertices()
1497 Иначе
1499   Возвращает static_cast<int>(m->bodyToCombinedMapping[0].size())
```

<a id="sym-497278"></a>

## BodyShapeEditor::GetMeshTriangles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1503 · function

```
const Eigen::Matrix<int,3,-1> & BodyShapeEditor::GetMeshTriangles(int lod) const
```

Возвращает результат индексирования m->meshTriangles значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа m->meshTriangles.

Границы Ctags · строки 1503–1506

```
1505 Возвращает m->meshTriangles[lod]
```

<a id="sym-497279"></a>

## BodyShapeEditor::GetPartWeightNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1508 · function

```
std::vector<std::string> BodyShapeEditor::GetPartWeightNames() const
```

AST · строки 1508–1517

```
1510 Объявляет — std::vector<std::string> names;
1511 Вызывает names.reserve(m->partWeights.size())
1512 Перебор — for (const auto& [name, weights] : m->partWeights)
1514   Вызывает names.push_back(name)
1516 Возвращает names
```

<a id="sym-497280"></a>

## BodyShapeEditor::GetPartWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1519 · function

```
const VertexWeights<float> * BodyShapeEditor::GetPartWeight(const std::string & name) const
```

AST · строки 1519–1527

```
1521 Объявляет — auto it = m->partWeights.find(name);
1522 Если (it != m->partWeights.end())
1524   Возвращает &it->second
1526 Возвращает nullptr
```

<a id="sym-497281"></a>

## BodyShapeEditor::SetBodyBlendMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1529 · function

```
void BodyShapeEditor::SetBodyBlendMask(const VertexWeights<float> & mask)
```

Выполняет присваивание m->bodyBlendMask из mask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1529–1532

```
1531 Записывает в m->bodyBlendMask значение mask
```

<a id="sym-497282"></a>

## BodyShapeEditor::GetBodyBlendMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1534 · function

```
const VertexWeights<float> * BodyShapeEditor::GetBodyBlendMask() const
```

AST · строки 1534–1537

```
1536 Возвращает m->bodyBlendMask.NumVertices() > 0 ? &m->bodyBlendMask : nullptr
```

<a id="sym-497283"></a>

## BodyShapeEditor::GetKeypoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1539 · function

```
const std::vector<BodyShapeEditor::Keypoint> & BodyShapeEditor::GetKeypoints() const
```

Границы Ctags · строки 1539–1542

```
1541 Возвращает m->keypoints
```

<a id="sym-497284"></a>

## BodyShapeEditor::GetMaxSkinWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1544 · function

```
const std::vector<int> & BodyShapeEditor::GetMaxSkinWeights() const
```

Границы Ctags · строки 1544–1547

```
1546 Возвращает m->maxSkinWeights
```

<a id="sym-497285"></a>

## BodyShapeEditor::SetMaxSkinWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1549 · function

```
void BodyShapeEditor::SetMaxSkinWeights(const std::vector<int> & maxSkinWeights)
```

Выполняет присваивание m->maxSkinWeights из maxSkinWeights. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1549–1549

```
1549 Записывает в m->maxSkinWeights значение maxSkinWeights
```

<a id="sym-497286"></a>

## BodyShapeEditor::SetThreadPool

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1552 · function

```
void BodyShapeEditor::SetThreadPool(const std::shared_ptr<TaskThreadPool> & threadPool)
```

Выполняет присваивание m->threadPool из threadPool. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1552–1552

```
1552 Записывает в m->threadPool значение threadPool
```

<a id="sym-497287"></a>

## BodyShapeEditor::GetNumFaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1553 · function

```
int BodyShapeEditor::GetNumFaceVertices() const
```

AST · строки 1553–1553

```
1553 Возвращает m->numFaceVertices
```

<a id="sym-497288"></a>

## BodyShapeEditor::ComputeOptimalLandmarkCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1555 · function

```
Camera<float> BodyShapeEditor::ComputeOptimalLandmarkCamera(const LandmarkConstraints2D<float> & landmarks,const Mesh<float> & targetMesh,const Eigen::Vector3f & targetOffset)
```

AST · строки 1555–1613

```
1560 Объявляет — const auto& targetLandmarks = landmarks.GetTargetLandmarks();
1561 Если (targetLandmarks.empty())
1562   Возвращает Camera<float>()
1565 Объявляет — Eigen::Matrix<float, 3, -1> verts = targetMesh.Vertices();
1566 Обновляет verts.colwise() операцией += с targetOffset
1567 Объявляет — const auto& cam = targetLandmarks[0].second;
1568 Объявляет — const Affine<float, 3, 3>& extr = cam.Extrinsics();
1569 Объявляет — const Eigen::Matrix3f& K = cam.Intrinsics();
1570 Объявляет — const Eigen::Matrix3f Rinv = extr.Linear().transpose();
1571 Объявляет — const Eigen::Vector3f origin = -Rinv * extr.Translation();
1573 Объявляет — std::vector<Eigen::Vector3f> positions;
1574 Объявляет — const int vertStep = std::max(1, static_cast<int>(verts.cols()) / 2000);
1575 Перебор — for (const auto& [instance, camera] : targetLandmarks)
1577   Объявляет — const auto& pts = instance.Points();
1578   Цикл — for (int j = 0; j < pts.cols(); ++j)
1580     Объявляет — Eigen::Vector3f rayDir;
1581     Записывает в rayDir.x() значение (pts(0, j) - K(0, 2)) / K(0, 0)
1582     Записывает в rayDir.y() значение (pts(1, j) - K(1, 2)) / K(1, 1)
1583     Записывает в rayDir.z() значение 1.0f
1584     Объявляет — Eigen::Vector3f dir = (Rinv * rayDir).normalized();
1586     Объявляет — float minPerpDist = std::numeric_limits<float>::max();
1587     Цикл — for (int i = 0; i < verts.cols(); i += vertStep)
1589       Объявляет — Eigen::Vector3f ov = verts.col(i) - origin;
1590       Объявляет — float t = ov.dot(dir);
1591       Если (t < 0)
1591         Переходит к следующей итерации — continue;
1592       Объявляет — float perpDist = (ov - t * dir).squaredNorm();
1593       Если (perpDist < minPerpDist)
1593         Записывает в minPerpDist значение perpDist
1595     Объявляет — const float threshold = minPerpDist * 100.0f + 1e-4f;
1596     Объявляет — float bestT = std::numeric_limits<float>::max();
1597     Объявляет — Eigen::Vector3f bestPos = Eigen::Vector3f::Zero();
1598     Цикл — for (int i = 0; i < verts.cols(); i += vertStep)
1600       Объявляет — Eigen::Vector3f ov = verts.col(i) - origin;
1601       Объявляет — float t = ov.dot(dir);
1602       Если (t < 0)
1602         Переходит к следующей итерации — continue;
1603       Объявляет — float perpDist = (ov - t * dir).squaredNorm();
1604       Если (perpDist < threshold && t < bestT)
1604         Записывает в bestT значение t
1604         Записывает в bestPos значение verts.col(i)
1606     Если (bestT < std::numeric_limits<float>::max())
1607       Вызывает positions.push_back(bestPos)
1611 Вызывает LOG_INFO("ComputeOptimalLandmarkCamera: {} 3D positions raycasted onto scan", positions.size())
1612 Возвращает ComputeCameraFromLandmarks(positions, cam.Width(), cam.Height())
```

<a id="sym-497289"></a>

## BodyShapeEditor::ComputeOptimalLandmarkCameraEx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1615 · function

```
BodyShapeEditor::FacePlaneResult BodyShapeEditor::ComputeOptimalLandmarkCameraEx(const LandmarkConstraints2D<float> & landmarks,const Mesh<float> & targetMesh,const Eigen::Vector3f & targetOffset,const AABBTree<float> * aabbTree)
```

AST · строки 1615–1747

```
1621 Объявляет — const auto& targetLandmarks = landmarks.GetTargetLandmarks();
1622 Если (targetLandmarks.empty())
1623   Возвращает FacePlaneResult()
1625 Объявляет — Eigen::Matrix<float, 3, -1> verts = targetMesh.Vertices();
1626 Обновляет verts.colwise() операцией += с targetOffset
1627 Объявляет — const auto& cam = targetLandmarks[0].second;
1628 Объявляет — const Affine<float, 3, 3>& extr = cam.Extrinsics();
1629 Объявляет — const Eigen::Matrix3f Rinv = extr.Linear().transpose();
1630 Объявляет — const Eigen::Vector3f origin = -Rinv * extr.Translation();
1633 Объявляет — std::unique_ptr<AABBTree<float>> localTree;
1634 Если (!aabbTree)
1636   Объявляет — Mesh<float> triMesh;
1637   Вызывает triMesh.SetVertices(verts)
1638   Если (targetMesh.NumTriangles() > 0)
1639     Вызывает triMesh.SetTriangles(targetMesh.Triangles())
1640   Иначе
1640     Если (targetMesh.NumQuads() > 0)
1642       Вызывает triMesh.SetQuads(targetMesh.Quads())
1643       Вызывает triMesh.Triangulate()
1645   Если (triMesh.NumTriangles() == 0)
1647     Вызывает LOG_WARNING("ComputeOptimalLandmarkCameraEx: mesh has no triangles")
1648     Возвращает FacePlaneResult()
1650   Записывает в localTree значение std::make_unique<AABBTree<float>>(triMesh.Vertices().transpose(), triMesh.Triangles().transpose())
1651   Записывает в aabbTree значение localTree.get()
1654 Объявляет — const auto& instance = targetLandmarks[0].first;
1655 Объявляет — const auto& pts = instance.Points();
1656 Объявляет — const auto& meshTris = targetMesh.Triangles();
1657 Объявляет — const auto& lmConfig = instance.GetLandmarkConfiguration();
1660 Объявляет — auto raycast = [&](int j) -> std::pair<Eigen::Vector3f, bool> { const Eigen::Vector3f direction = cam.Unproject(pts.col(j), 1.0f, true) - origin; const auto [triIdx, bary, dist] = aabbTree->intersectRay(origin.transpose(), direction.transpose()); if (triIdx >= 0) { const Eigen::Vector3i tri = meshTris.col(triIdx); return { bary[0] * verts.col(tri[0]) + bary[1] * verts.col(tri[1]) + bary[2] * verts.col(tri[2]), true }; } return { Eigen::Vector3f::Zero(), false }; };
1673 Объявляет — auto classifyRegion = [](const std::string& name) -> std::string { const bool isLeft = name.size() >= 2 && name.substr(name.size() - 2) == "_l"; const bool isRight = name.size() >= 2 && name.substr(name.size() - 2) == "_r"; const bool isEyeOrBrow = name.find("eye") != std::string::npos || // this check includes names with eyelid in name.find("brow") != std::string::npos || name.find("pupil") != std::string::npos || name.find("iris") != std::string::npos; const bool isMouth = name.find("lip") != std::string::npos || name.find("mouth") != std::string::npos || name.find("tooth") != std::string::npos || name.find("chin") != std::string::npos; if (isEyeOrBrow && isLeft) return "eye_left"; if (isEyeOrBrow && isRight) return "eye_right"; if (isMouth) return "mouth"; return ""; };
1693 Объявляет — std::vector<Eigen::Vector3f> positions;
1695 Если (lmConfig)
1698   Объявляет — std::map<std::string, std::vector<Eigen::Vector3f>> regionHits;
1700   Объявляет — std::set<std::string> unmatchedNames;
1703   Перебор — for (const auto& [name, idx] : lmConfig->LandmarkMapping())
1705     Объявляет — auto [pos, hit] = raycast(idx);
1706     Если (!hit)
1706       Переходит к следующей итерации — continue;
1707     Объявляет — std::string region = classifyRegion(name);
1708     Если (!region.empty())
1709       Вызывает regionHits[region].push_back(pos)
1710     Иначе
1711       Вызывает unmatchedNames.insert(name)
1715   Перебор — for (const auto& [name, indices] : lmConfig->CurvesMapping())
1717     Объявляет — std::string region = classifyRegion(name);
1718     Если (region.empty())
1718       Вызывает unmatchedNames.insert(name)
1718       Переходит к следующей итерации — continue;
1719     Перебор — for (int idx : indices)
1721       Объявляет — auto [pos, hit] = raycast(idx);
1722       Если (hit)
1722         Вызывает regionHits[region].push_back(pos)
1727   Перебор — for (const auto& [regionName, hits] : regionHits)
1729     Если (hits.empty())
1729       Переходит к следующей итерации — continue;
1730     Объявляет — Eigen::Vector3f centroid = Eigen::Vector3f::Zero();
1731     Перебор — for (const auto& h : hits)
1731       Обновляет centroid операцией += с h
1732     Обновляет centroid операцией /= с static_cast<float>(hits.size())
1733     Вызывает positions.push_back(centroid)
1736 Иначе
1739   Цикл — for (int j = 0; j < pts.cols(); ++j)
1741     Объявляет — auto [pos, hit] = raycast(j);
1742     Если (hit)
1742       Вызывает positions.push_back(pos)
1746 Возвращает ComputeCameraFromLandmarksEx(positions, cam.Width(), cam.Height())
```

<a id="sym-497290"></a>

## BodyShapeEditor::ComputeOptimalLandmarkCameraEx::__anon849f52d80a02

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1660 · function

```
std::pair<Eigen::Vector3f,bool> BodyShapeEditor::ComputeOptimalLandmarkCameraEx::__anon849f52d80a02(int j)
```

Лямбда AST · строки 1660–1669

```
1660 Захват лямбды — [&]
1661 Объявляет — const Eigen::Vector3f direction = cam.Unproject(pts.col(j), 1.0f, true) - origin;
1662 Объявляет — const auto [triIdx, bary, dist] = aabbTree->intersectRay(origin.transpose(), direction.transpose());
1663 Если (triIdx >= 0)
1665   Объявляет — const Eigen::Vector3i tri = meshTris.col(triIdx);
1666   Возвращает { bary[0] * verts.col(tri[0]) + bary[1] * verts.col(tri[1]) + bary[2] * verts.col(tri[2]), true }
1668 Возвращает { Eigen::Vector3f::Zero(), false }
```

<a id="sym-497291"></a>

## BodyShapeEditor::ComputeOptimalLandmarkCameraEx::__anon849f52d80b02

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1673 · function

```
std::string BodyShapeEditor::ComputeOptimalLandmarkCameraEx::__anon849f52d80b02(const std::string& name)
```

Лямбда AST · строки 1673–1691

```
1673 Захват лямбды — []
1674 Объявляет — const bool isLeft = name.size() >= 2 && name.substr(name.size() - 2) == "_l";
1675 Объявляет — const bool isRight = name.size() >= 2 && name.substr(name.size() - 2) == "_r";
1677 Объявляет — const bool isEyeOrBrow = name.find("eye") != std::string::npos || // this check includes names with eyelid in name.find("brow") != std::string::npos || name.find("pupil") != std::string::npos || name.find("iris") != std::string::npos;
1682 Объявляет — const bool isMouth = name.find("lip") != std::string::npos || name.find("mouth") != std::string::npos || name.find("tooth") != std::string::npos || name.find("chin") != std::string::npos;
1687 Если (isEyeOrBrow && isLeft)
1687   Возвращает "eye_left"
1688 Если (isEyeOrBrow && isRight)
1688   Возвращает "eye_right"
1689 Если (isMouth)
1689   Возвращает "mouth"
1690 Возвращает ""
```

<a id="sym-497292"></a>

## BodyShapeEditor::SetFacePatchBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1749 · function

```
void BodyShapeEditor::SetFacePatchBlendModel(std::shared_ptr<PatchBlendModel<float>> facePatchModel)
```

AST · строки 1749–1757

```
1751 Записывает в m->facePatchBlendModel значение std::move(facePatchModel)
1755 Если (m->facePatchBlendModel)
1756   Записывает в m->numFaceVertices значение m->facePatchBlendModel->NumVertices()
```

<a id="sym-497293"></a>

## BodyShapeEditor::GetModelMeshExtents

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1759 · function

```
Eigen::Vector3f BodyShapeEditor::GetModelMeshExtents() const
```

AST · строки 1759–1768

```
1761 Объявляет — Eigen::Vector3f ModelMeshExtents(100.f, 170.f, 40.f);
1762 Если (m->rigGeometry)
1764   Объявляет — const Eigen::Matrix3Xf& mv = m->rigGeometry->GetMesh(0).Vertices();
1765   Записывает в ModelMeshExtents значение mv.rowwise().maxCoeff() - mv.rowwise().minCoeff()
1767 Возвращает ModelMeshExtents
```

<a id="sym-497294"></a>

## BodyShapeEditor::Private::CalculateCombinedLods

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1770 · function

```
void BodyShapeEditor::Private::CalculateCombinedLods(BodyShapeEditor::State & state) const
```

Границы Ctags · строки 1770–1794

```
1772 Если (combinedLodGenerationData)
1774   Объявляет — std::map<std::string, Eigen::Matrix<float, 3, -1>> lod0Vertices, higherLodVertices;
1775   Объявляет — const auto baseMeshes = combinedLodGenerationData->Lod0MeshNames();
1776   Если (baseMeshes.size() != 1)
1778     Вызывает CARBON_CRITICAL("There should be 1 lod 0 mesh for the combined body model")
1780   Записывает в lod0Vertices[baseMeshes[0]] значение state.m->RigMeshes[0].Vertices()
1782   Объявляет — bool bCalculatedLods = combinedLodGenerationData->Apply(lod0Vertices, higherLodVertices);
1783   Если (!bCalculatedLods)
1785     Вызывает CARBON_CRITICAL("Failed to generate lods for the combined body model")
1787   Перебор — for (const auto& lodVertices : higherLodVertices)
1789     Объявляет — int lod = combinedLodGenerationData->LodForMesh(lodVertices.first);
1790     Вызывает state.m->RigMeshes[static_cast<size_t>(lod)].SetVertices(lodVertices.second)
1791     Вызывает state.m->RigMeshes[static_cast<size_t>(lod)].CalculateVertexNormals(true, VertexNormalComputationType::AreaWeighted, /*stableNormalize=*/true)
```

<a id="sym-497295"></a>

## BodyShapeEditor::CreateState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1796 · function

```
std::shared_ptr<BodyShapeEditor::State> BodyShapeEditor::CreateState() const
```

AST · строки 1796–1813

```
1798 Объявляет — auto state = std::shared_ptr<State>(new State());
1799 Записывает в state->m->GuiControls значение Eigen::VectorX<float>::Zero(m->poseLogic->NumGUIControls())
1800 Записывает в state->m->Constraints значение m->Constraints
1801 Записывает в state->m->JointBindMatrices значение m->rigGeometry->GetBindMatrices()
1802 Записывает в state->m->JointDeltas значение Eigen::Matrix<float, 3, -1>::Zero(3,m->rigGeometry->NumJoints())
1803 Записывает в state->m->VertexDeltas значение Eigen::Matrix<float,3 , -1>::Zero(3, m->rigGeometry->GetMesh(0).Vertices().cols())
1804 Записывает в state->m->ModelVersion значение m->ModelVersion
1806 Если (m->facePatchBlendModel)
1808   Записывает в state->m->faceState значение m->facePatchBlendModel->CreateState()
1811 Вызывает EvaluateState(*state)
1812 Возвращает state
```

<a id="sym-497296"></a>

## BodyShapeEditor::EvaluateState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1815 · function

```
void BodyShapeEditor::EvaluateState(State & State) const
```

Передаёт управление EvaluateState с аргументами State, CalcStrategy::Auto, State.m->EvaluatePose. Сам вызов записан как отдельная инструкция.

AST · строки 1815–1819

```
1818 Вызывает EvaluateState(State, CalcStrategy::Auto, State.m->EvaluatePose)
```

<a id="sym-497297"></a>

## BodyShapeEditor::EvaluateState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 1821 · function

```
void BodyShapeEditor::EvaluateState(State & State,CalcStrategy strategy,bool isEvaluatingPose) const
```

AST · строки 1821–2055

```
1827 Если (m->meshTriangles.empty())
1829   Вызывает LOG_WARNING("EvaluateState: meshTriangles empty (model not loaded?) — skipping")
1830   Завершает вызов без значения
1832 Вызывает State.m->CustomSkinning.resize(0, 0)
1833 Объявляет — Eigen::VectorXf GuiControls = State.m->GuiControls;
1839 Объявляет — const bool useNonlinearPath = (strategy == CalcStrategy::Auto) ? isEvaluatingPose : (strategy == CalcStrategy::Nonlinear) ? true : false;
1843 Если (!isEvaluatingPose)
1845   Объявляет — const auto& names = m->poseLogic->GuiControlNames();
1846   Цикл — for (int i = 0; i < (int)names.size(); ++i)
1848     Если (names[i].starts_with("pose_driver") || names[i].starts_with("pose_rigid_pelvis"))
1850       Записывает в GuiControls[i] значение 0.0f
1854 Иначе
1854   Если (State.m->poseBlend > 0.0f)
1857     Объявляет — const float factor = 1.0f - State.m->poseBlend;
1858     Перебор — for (int poseIndex : m->poseIndices)
1860       Если (poseIndex < GuiControls.size())
1862         Обновляет GuiControls[poseIndex] операцией *= с factor
1866 Записывает в State.m->RawControls значение m->poseLogic->EvaluateRawControls(GuiControls).Value()
1867 Объявляет — Eigen::Matrix3Xf vertices;
1870 Объявляет — Eigen::Matrix<float, 3, -1> faceOffset;
1871 Объявляет — bool hasFaceOffset = false;
1872 Если (m->facePatchBlendModel && State.m->faceState)
1874   Объявляет — Eigen::Matrix<float, 3, -1> faceVertices = m->facePatchBlendModel->DeformedVertices(*State.m->faceState);
1875   Объявляет — const Eigen::Matrix<float, 3, -1>& baseVertices = m->facePatchBlendModel->BaseVertices();
1876   Записывает в faceOffset значение faceVertices - baseVertices
1877   Записывает в hasFaceOffset значение true
1880 Если (useNonlinearPath)
1883   Объявляет — BodyGeometry<float>::State geometryState;
1884   Объявляет — const DiffData<float> joints = m->poseLogic->EvaluateJoints(0, State.m->RawControls);
1885   Объявляет — const DiffData<float> rbfPsd = m->rbfLogic->EvaluatePoseControlsFromJoints(joints, true);
1886   Объявляет — const DiffData<float> rbfJoints = m->poseLogic->EvaluateRbfJoints(0, rbfPsd);
1887   Объявляет — const DiffData<float> twistedJoints = m->twistSwingLogic->EvaluateJointsFromJoints(joints + rbfJoints);
1890   Объявляет — const int totalVertices = m->rigGeometry->GetMesh(0).NumVertices();
1891   Объявляет — Eigen::Matrix<float, 3, -1> fullOffset = Eigen::Matrix<float, 3, -1>::Zero(3, totalVertices);
1893   Если (State.m->VertexDeltas.size() > 0)
1895     Записывает в fullOffset значение State.m->VertexDeltaScale * State.m->VertexDeltas
1897   Если (State.m->BodySeamDelta.cols() == totalVertices && State.m->faceBlend > 0.0f && State.m->seamBlend > 0.0f)
1899     Обновляет fullOffset операцией += с (State.m->faceBlend * State.m->seamBlend) * State.m->BodySeamDelta
1901   Если (hasFaceOffset && State.m->faceBlend > 0.0f)
1903     Обновляет fullOffset.leftCols(m->numFaceVertices) операцией += с State.m->faceBlend * faceOffset
1906   Если (fullOffset.squaredNorm() > 0)
1908     Вызывает m->rigGeometry->EvaluateBodyGeometryWithOffset(0, fullOffset, twistedJoints, State.m->RawControls, geometryState)
1910   Иначе
1912     Вызывает m->rigGeometry->EvaluateBodyGeometry(0, twistedJoints, State.m->RawControls, geometryState)
1914   Записывает в vertices значение geometryState.Vertices().Matrix()
1915   Записывает в State.m->WorldMatrices значение geometryState.GetWorldMatrices()
1917 Иначе
1920   Объявляет — const int numVertices = m->rigGeometry->GetMesh(0).NumVertices();
1921   Объявляет — Eigen::VectorXf rawLocalControls = State.m->RawControls(m->rawLocalIndices);
1922   Если (m->threadPool)
1924     Вызывает vertices.resize(3, numVertices)
1925     Вызывает ParallelNoAliasGEMV<float>(vertices.reshaped(), m->identityVertexEvaluationMatrix, rawLocalControls, m->threadPool.get())
1926     Если (((int)State.m->VertexDeltas.cols() == m->rigGeometry->GetMesh(0).NumVertices()) && (State.m->VertexDeltaScale > 0))
1928       Обновляет vertices операцией += с m->rigGeometry->GetMesh(0).Vertices() + State.m->VertexDeltaScale * State.m->VertexDeltas
1930     Иначе
1932       Обновляет vertices операцией += с m->rigGeometry->GetMesh(0).Vertices()
1935   Иначе
1937     Записывает в vertices значение (m->identityVertexEvaluationMatrix * rawLocalControls + m->rigGeometry->GetMesh(0).Vertices().reshaped()).reshaped(3, numVertices)
1938     Если (((int)State.m->VertexDeltas.cols() == m->rigGeometry->GetMesh(0).NumVertices()) && (State.m->VertexDeltaScale > 0))
1940       Обновляет vertices операцией += с State.m->VertexDeltaScale * State.m->VertexDeltas
1944   Если (hasFaceOffset && State.m->faceBlend > 0.0f)
1946     Обновляет vertices.leftCols(m->numFaceVertices) операцией += с State.m->faceBlend * faceOffset
1948   Если (State.m->BodySeamDelta.cols() == numVertices && State.m->faceBlend > 0.0f && State.m->seamBlend > 0.0f)
1950     Обновляет vertices операцией += с (State.m->faceBlend * State.m->seamBlend) * State.m->BodySeamDelta
1957   Объявляет — const DiffData<float> jointsForRoot = m->poseLogic->EvaluateJoints(0, State.m->RawControls);
1958   Объявляет — const auto& jv = jointsForRoot.Value();
1959   Объявляет — const Eigen::Matrix3f rootRotation = EulerXYZ(jv[3], jv[4], jv[5]);
1960   Объявляет — const Eigen::Vector3f rootTranslation = jv.segment<3>(0);
1961   Записывает в vertices значение vertices.colwise() + rootTranslation
1964 Объявляет — const DiffData<float> joints = m->poseLogic->EvaluateJoints(0, State.m->RawControls);
1965 Объявляет — Eigen::Vector3f rootJointOffset = joints.Value().segment<3>(0);
1967 Объявляет — Eigen::VectorXf jointDeltas = m->identityJointEvaluationMatrix * State.m->RawControls(m->rawLocalIndices);
1969 Перебор — for(int ji : m->jointEstimator.CoreJoints())
1971   Записывает в State.m->JointBindMatrices[ji].translation() значение jointDeltas.segment(3 * ji, 3) + m->rigGeometry->GetBindMatrices()[ji].translation()
1972   Если (State.m->JointDeltas.cols() > 0)
1974     Обновляет State.m->JointBindMatrices[ji].translation() операцией += с State.m->VertexDeltaScale * State.m->JointDeltas.col(ji)
1980 Перебор — for(int ji : m->jointEstimator.CoreJoints())
1982   Обновляет State.m->JointBindMatrices[ji].translation() операцией += с rootJointOffset
1985 Объявляет — Eigen::Matrix<float, 3, -1> jointBindPose;
1986 Вызывает jointBindPose.resize(3, State.m->JointBindMatrices.size())
1987 Цикл — for(int ji = 0; ji < jointBindPose.cols(); ji++)
1989   Записывает в jointBindPose.col(ji) значение State.m->JointBindMatrices[ji].translation()
1992 Объявляет — const auto& vjm = m->jointEstimator.VertexJointMatrix();
1993 Объявляет — const auto& jjm = m->jointEstimator.JointJointMatrix();
1994 Объявляет — const auto dependentJoints = (jointBindPose * jjm).eval();
1995 Перебор — for(int ji : m->jointEstimator.DependentJoints())
1997   Записывает в State.m->JointBindMatrices[ji].translation() значение dependentJoints.col(ji)
1999 Объявляет — const auto surfaceJoints = (vertices * vjm).eval();
2000 Перебор — for(int ji : m->jointEstimator.SurfaceJoints())
2002   Записывает в State.m->JointBindMatrices[ji].translation() значение surfaceJoints.col(ji) + State.m->VertexDeltaScale * State.m->JointDeltas.col(ji)
2004 Если (!isEvaluatingPose)
2006   Записывает в State.m->WorldMatrices значение State.m->JointBindMatrices
2009 Записывает в vertices значение ScaleVertices(vertices, State.m->ScaleFactor)
2011 Вызывает ScaleJointMatrices( State.m->JointBindMatrices, State.m->ScaleFactor)
2012 Вызывает ScaleJointMatrices( State.m->WorldMatrices, State.m->ScaleFactor)
2014 Если (State.m->FloorOffsetApplied)
2017   Объявляет — float floorOffset = 0;
2018   Если (m->floorIndex >= 0)
2020     Записывает в floorOffset значение vertices.row(1)[m->floorIndex]
2022   Иначе
2024     Записывает в floorOffset значение vertices.row(1).minCoeff()
2026   Обновляет vertices.row(1).array() операцией -= с floorOffset
2028   Объявляет — Eigen::Vector3f offsetTranslation(0.0f, floorOffset, 0.0f);
2029   Цикл — for (int i = 1; i < (int)State.m->JointBindMatrices.size(); i++)
2031     Обновляет State.m->JointBindMatrices[i].translation() операцией -= с offsetTranslation
2032     Обновляет State.m->WorldMatrices[i].translation() операцией -= с offsetTranslation
2035 Записывает в State.m->JointBindMatrices[0].translation() значение Eigen::Vector3f::Zero()
2036 Записывает в State.m->WorldMatrices[0].translation() значение Eigen::Vector3f::Zero()
2038 Вызывает State.m->RigMeshes.resize(m->meshTriangles.size())
2039 Цикл — for (size_t i = 0; i < m->meshTriangles.size(); ++i)
2041   Если (State.m->RigMeshes[i].NumTriangles() != (int)m->meshTriangles[i].cols())
2043     Вызывает State.m->RigMeshes[i].SetTriangles(m->meshTriangles[i])
2048 Вызывает State.m->RigMeshes[0].SetVertices(vertices)
2049 Вызывает State.m->RigMeshes[0].CalculateVertexNormals(true, VertexNormalComputationType::AreaWeighted, /*stableNormalize=*/true, m->threadPool.get())
2052 Вызывает m->CalculateCombinedLods(State)
2053 Вызывает BodyMeasurement::UpdateBodyMeasurementPoints(State.m->Constraints, vertices, State.m->RigMeshes[0].VertexNormals(), *m->heTopology, nullptr)
2054 Записывает в State.m->ConstraintMeasurements значение BodyMeasurement::GetBodyMeasurements(State.m->Constraints, State.m->RigMeshes[0].Vertices(), State.m->RawControls)
```

<a id="sym-497298"></a>

## BodyShapeEditor::SetEvaluatePose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2057 · function

```
void BodyShapeEditor::SetEvaluatePose(State & state,bool evaluatePose) const
```

AST · строки 2057–2103

```
2059 Если (state.m->EvaluatePose == evaluatePose)
2059   Завершает вызов без значения
2062 Если (state.m->VertexDeltas.squaredNorm() == 0.0f)
2064   Записывает в state.m->EvaluatePose значение evaluatePose
2065   Вызывает EvaluateState(state)
2066   Завершает вызов без значения
2076 Объявляет — State captureCopy(state);
2077 Записывает в captureCopy.m->VertexDeltaScale значение 1.0f
2078 Записывает в captureCopy.m->faceBlend значение 1.0f
2079 Записывает в captureCopy.m->seamBlend значение 1.0f
2080 Записывает в captureCopy.m->FloorOffsetApplied значение false
2082 Объявляет — State baselineCopy(state);
2083 Записывает в baselineCopy.m->VertexDeltaScale значение 1.0f
2084 Записывает в baselineCopy.m->faceBlend значение 1.0f
2085 Записывает в baselineCopy.m->seamBlend значение 1.0f
2086 Записывает в baselineCopy.m->FloorOffsetApplied значение false
2087 Записывает в baselineCopy.m->EvaluatePose значение evaluatePose
2089 Объявляет — const CalcStrategy oldStrategy = state.m->EvaluatePose ? CalcStrategy::Nonlinear : CalcStrategy::Linear;
2090 Объявляет — const CalcStrategy newStrategy = evaluatePose ? CalcStrategy::Nonlinear : CalcStrategy::Linear;
2092 Вызывает EvaluateState(captureCopy, oldStrategy, /*isEvaluatingPose=*/false)
2093 Вызывает EvaluateState(baselineCopy, newStrategy, /*isEvaluatingPose=*/false)
2095 Объявляет — const Eigen::Matrix<float, 3, -1>& capturedMesh = captureCopy.m->RigMeshes[0].Vertices();
2096 Объявляет — const Eigen::Matrix<float, 3, -1>& baselineMesh = baselineCopy.m->RigMeshes[0].Vertices();
2098 Объявляет — const float scaleFactor = (state.m->ScaleFactor != 0.0f) ? state.m->ScaleFactor : 1.0f;
2099 Объявляет — const float vds = (state.m->VertexDeltaScale != 0.0f) ? state.m->VertexDeltaScale : 1.0f;
2100 Обновляет state.m->VertexDeltas операцией += с (capturedMesh - baselineMesh) / (scaleFactor * vds)
2101 Записывает в state.m->EvaluatePose значение evaluatePose
2102 Вызывает EvaluateState(state)
```

<a id="sym-497299"></a>

## BodyShapeEditor::UpdateGuiFromRawControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2105 · function

```
void BodyShapeEditor::UpdateGuiFromRawControls(State & state) const
```

AST · строки 2105–2120

```
2107 Объявляет — const Eigen::VectorXf prevRawControls = state.m->RawControls;
2109 Записывает в state.m->GuiControls значение Eigen::VectorXf::Zero(m->poseLogic->NumGUIControls())
2110 Записывает в state.m->GuiControls(m->globalIndices) значение m->rawToGlobalGuiControlsSolveMatrix * prevRawControls
2111 Объявляет — Eigen::VectorXf newRawControls = m->poseLogic->EvaluateRawControls(state.m->GuiControls).Value();
2112 Цикл — for (int vID = 0; vID < (int)m->rawToGuiControls.size(); ++vID)
2114   Объявляет — const int guiID = m->rawToGuiControls[vID];
2115   Если (guiID >= 0)
2117     Обновляет state.m->GuiControls[guiID] операцией += с prevRawControls[vID] - newRawControls[vID]
```

<a id="sym-497300"></a>

## BodyShapeEditor::NumLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2122 · function

```
int BodyShapeEditor::NumLODs() const
```

AST · строки 2122–2132

```
2124 Если (!m->combinedLodGenerationData)
2126   Возвращает 1
2128 Иначе
2130   Возвращает static_cast<int>(m->combinedLodGenerationData->HigherLodMeshNames().size()) + 1
```

<a id="sym-497301"></a>

## FindMissing

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2134 · function

```
std::vector<int> FindMissing(int totalInputs,const std::vector<int> & selected)
```

AST · строки 2134–2153

```
2136 Объявляет — std::vector<bool> isSelected(totalInputs, false);
2138 Перебор — for (int control : selected)
2140   Записывает в isSelected[control] значение true
2143 Объявляет — std::vector<int> missing;
2144 Цикл — for (int i = 0; i < totalInputs; ++i)
2146   Если (!isSelected[i])
2148     Вызывает missing.push_back(i)
2152 Возвращает missing
```

<a id="sym-497302"></a>

## NonZeroMaskVerticesIntersection

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2155 · function

```
std::vector<int> NonZeroMaskVerticesIntersection(const std::vector<int> & mapping,const std::vector<int> & mask)
```

AST · строки 2155–2169

```
2157 Объявляет — std::unordered_set<int> maskSet(mask.begin(), mask.end());
2158 Объявляет — std::vector<int> result;
2160 Перебор — for (int idx : mapping)
2162   Если (maskSet.contains(idx))
2164     Вызывает result.push_back(idx)
2168 Возвращает result
```

<a id="sym-497303"></a>

## ClosestIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2171 · function

```
int ClosestIndex(int queryIndex,std::vector<int> & targetIndices,const Eigen::Matrix<float,3,-1> & vertexPositions)
```

AST · строки 2171–2189

```
2173 Объявляет — float distance = 1e5f;
2174 Объявляет — int resultIndex = -1;
2176 Объявляет — const Eigen::Vector3f queryVertex = vertexPositions.col(queryIndex);
2177 Цикл — for (int i = 0; i < (int)targetIndices.size(); ++i)
2179   Объявляет — const Eigen::Vector3f targetVertex = vertexPositions.col(targetIndices[i]);
2180   Объявляет — float currentDistance = (targetVertex - queryVertex).norm();
2181   Если (currentDistance < distance)
2183     Записывает в distance значение currentDistance
2184     Записывает в resultIndex значение targetIndices[i]
2188 Возвращает resultIndex
```

<a id="sym-497304"></a>

## BodyShapeEditor::JointEstimator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2191 · function

```
const BodyJointEstimator & BodyShapeEditor::JointEstimator()
```

Границы Ctags · строки 2191–2191

```
2191 Возвращает m->jointEstimator
```

<a id="sym-497305"></a>

## BodyShapeEditor::UpdateSkinningAndRBF

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2193 · function

```
void BodyShapeEditor::UpdateSkinningAndRBF(const Eigen::VectorXf & rawControls,const Eigen::VectorXf & joints,std::shared_ptr<BodyGeometry<float>> poseGeometry,std::shared_ptr<BodyLogic<float>> poseLogic) const
```

AST · строки 2193–2214

```
2195 Объявляет — Eigen::Matrix3Xf restPoses = poseGeometry->GetJointRestPoses();
2197 Объявляет — BodyGeometry<float>::State state;
2198 Вызывает m->rigGeometry->EvaluateBodyGeometry(0, joints, rawControls, state)
2199 Объявляет — std::vector<Eigen::Affine3f> world = state.GetWorldMatrices();
2200 Объявляет — const SparseMatrix<float> jointVertexMatrix = m->jointEstimator.VertexJointMatrix().transpose();
2202 Перебор — for (int jID : m->jointEstimator.SurfaceJoints())
2204   Объявляет — SparseMatrix<float>::InnerIterator it(jointVertexMatrix, jID);
2205   Объявляет — const int vID = it.col();
2206   Объявляет — int parentID = m->rigGeometry->GetJointParentIndices()[jID];
2207   Объявляет — auto affine = world[jID];
2208   Записывает в affine.translation() значение state.Vertices().Matrix().col(vID)
2209   Записывает в restPoses.col(jID) значение (world[parentID].inverse() * affine).translation()
2211 Записывает в poseGeometry->GetJointRestPoses() значение restPoses
2212 Вызывает poseGeometry->UpdateBindPoses()
2213 Записывает в poseLogic->GetRbfJointMatrix(0) значение m->rbfPCA.calculateResult(m->rawToGlobalGuiControlsSolveMatrix * rawControls)
```

<a id="sym-497306"></a>

## BodyShapeEditor::SolveForTemplateMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2216 · function

```
Vector<float> BodyShapeEditor::SolveForTemplateMesh(State & State,const Eigen::Ref<const Eigen::Matrix<float,3,-1>> TargetMesh,const FitToTargetOptions & options,ConstArrayView<float> inJointRotations,Eigen::VectorXf vertexWeightOverride,IterationFunc iterationFunc)
```

AST · строки 2216–2349

```
2218 Объявляет — auto poseGeometry = m->rigGeometry->Clone();
2219 Объявляет — auto poseLogic = m->poseLogic->Clone();
2220 Объявляет — int combinedVertexCount = m->rigGeometry->GetMesh(0).Vertices().cols();
2221 Объявляет — Eigen::Matrix<float, 3, -1> TargetMeshCombined(3, combinedVertexCount);
2222 Вызывает State.m->JointDeltas.setZero()
2223 Вызывает TargetMeshCombined.setZero()
2224 Объявляет — const auto& ArchBindMatrices = m->rigGeometry->GetBindMatrices();
2225 Цикл — for (int i = 0; i < m->rigGeometry->NumJoints(); ++i)
2227   Записывает в State.m->JointBindMatrices[i].linear() значение ArchBindMatrices[i].linear()
2234 Объявляет — std::vector<uint8_t> hasTarget(combinedVertexCount, 0);
2235 Если (TargetMesh.cols() != combinedVertexCount)
2237   Цикл — for (int i = 0; i < m->bodyToCombinedMapping[0].size(); ++i)
2239     Объявляет — const int ci = m->bodyToCombinedMapping[0][i];
2240     Если (ci >= 0 && ci < combinedVertexCount)
2242       Записывает в TargetMeshCombined.col(ci) значение TargetMesh.col(i)
2243       Записывает в hasTarget[ci] значение 1
2247 Иначе
2249   Записывает в TargetMeshCombined значение TargetMesh
2250   Вызывает std::fill(hasTarget.begin(), hasTarget.end(), 1)
2253 Объявляет — std::vector<std::pair<int, Eigen::Vector3f>> keypointCorrespondences;
2254 Если (!m->fitToTargetIndices.empty())
2256   Вызывает keypointCorrespondences.reserve(m->fitToTargetIndices.size())
2257   Перебор — for (int idx : m->fitToTargetIndices)
2259     Если (idx >= 0 && idx < combinedVertexCount && hasTarget[idx])
2260       Вызывает keypointCorrespondences.emplace_back(idx, TargetMeshCombined.col(idx))
2263 Иначе
2265   Вызывает keypointCorrespondences.reserve(combinedVertexCount)
2266   Цикл — for (int i = 0; i < combinedVertexCount; ++i)
2268     Если (hasTarget[i])
2269       Вызывает keypointCorrespondences.emplace_back(i, TargetMeshCombined.col(i))
2277 Объявляет — BodySolveConfiguration solveConfig;
2278 Вызывает solveConfig.body["keypoint"].Set(solveConfig.body["icp"].Value<float>()/TargetMesh.cols())
2279 Вызывает solveConfig.body["icp"].Set(0.0f)
2280 Вызывает solveConfig.body["iterations"].Set(5)
2282 Вызывает State.m->GuiControls.setZero()
2284 Объявляет — BodyShapeEditorTarget solveTarget;
2285 Вызывает solveTarget.SetMesh(BodyShapeEditorTarget::MeshSlot::Combined, std::make_shared<Mesh<float>>())
2286 Перебор — for (const auto& [vIdx, tgt] : keypointCorrespondences)
2287   Вызывает solveTarget.AddKeypoint(vIdx, tgt)
2288 Вызывает solveTarget.SetJointRotations(inJointRotations)
2296 Объявляет — std::vector<int> lockedControlIndices;
2297 Если (TargetMesh.cols() != combinedVertexCount)
2299   Объявляет — const auto& names = poseLogic->GuiControlNames();
2300   Цикл — for (int i = 0; i < (int)names.size(); ++i)
2302     Если (names[i].starts_with("pose_driver_neck") || names[i].starts_with("pose_driver_spine_05"))
2304       Вызывает lockedControlIndices.push_back(i)
2306   Вызывает LOG_INFO("SolveForTemplateMesh: body-only target — locking {} neck+spine_05 driver controls", (int)lockedControlIndices.size())
2310 Объявляет — Vector<float> result = SolveForArbitraryMeshWithICP( State, solveTarget, solveConfig, lockedControlIndices, iterationFunc );
2318 Объявляет — auto geometryState = m->StatePoolJacobian.Aquire();
2319 Объявляет — const DiffData<float> rawControls = poseLogic->EvaluateRawControls(result);
2320 Объявляет — const DiffData<float> joints = poseLogic->EvaluateJoints(0, rawControls);
2321 Объявляет — const DiffData<float> rbfPsd = m->rbfLogic->EvaluatePoseControlsFromJoints(joints, true);
2322 Объявляет — const DiffData<float> rbfJoints = poseLogic->EvaluateRbfJoints(0, rbfPsd);
2323 Объявляет — const DiffData<float> twistedJoints = m->twistSwingLogic->EvaluateJointsFromJoints(joints + rbfJoints);
2324 Вызывает poseGeometry->EvaluateBodyGeometry(0, twistedJoints, rawControls, *geometryState)
2330 Записывает в State.m->VertexDeltas значение Eigen::Matrix<float, 3, -1>::Zero(3, combinedVertexCount)
2331 Вызывает SetNeutralMesh(State, TargetMesh)
2337 Если (TargetMesh.cols() != TargetMeshCombined.cols())
2339   Вызывает AdaptNeckSeam(State, /*laplacianWeight=*/1.5f, /*rings=*/12, /*iterations=*/15, SeamLockSide::Body)
2341 Иначе
2343   Вызывает State.m->BodySeamDelta.setZero()
2346 Вызывает EvaluateState(State)
2348 Возвращает result
```

<a id="sym-497307"></a>

## BodyShapeEditor::AdaptNeckSeam

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2351 · function

```
void BodyShapeEditor::AdaptNeckSeam(State & state,float laplacianWeight,int rings,int iterations,SeamLockSide lockSide)
```

AST · строки 2351–2601

```
2354 Объявляет — Timer totalTimer;
2355 Объявляет — const int numSeamVerts = m->neckSeamIndices.empty() ? 0 : (int)m->neckSeamIndices[0].size();
2356 Объявляет — const char* lockName = (lockSide == SeamLockSide::None) ? "none" : (lockSide == SeamLockSide::Body) ? "body" : "face";
2359 Вызывает LOG_INFO("AdaptNeckSeam: start — rings={}, iterations={}, laplacianWeight={}, neckSeamVerts={}, lock={}", rings, iterations, laplacianWeight, numSeamVerts, lockName)
2361 Если (rings <= 0 || iterations <= 0 || numSeamVerts == 0)
2363   Вызывает LOG_INFO("AdaptNeckSeam: skipped (rings<=0 or iters<=0 or no seam)")
2364   Завершает вызов без значения
2370 Объявляет — const int numCombined = static_cast<int>(m->rigGeometry->GetMesh(0).Vertices().cols());
2371 Объявляет — const int numFace = m->numFaceVertices;
2376 Объявляет — Timer adjTimer;
2377 Объявляет — std::vector<int> adjOffsets(numCombined + 1, 0);
2378 Объявляет — const auto& tris = m->meshTriangles[0];
2379 Цикл — for (int t = 0; t < tris.cols(); ++t)
2380   Цикл — for (int k = 0; k < 3; ++k)
2380     Обновляет adjOffsets[tris(k, t) + 1] операцией += с 2
2381 Цикл — for (int i = 0; i < numCombined; ++i)
2381   Обновляет adjOffsets[i + 1] операцией += с adjOffsets[i]
2382 Объявляет — std::vector<int> adj(adjOffsets.back());
2383 Объявляет — std::vector<int> cursor(numCombined, 0);
2384 Цикл — for (int t = 0; t < tris.cols(); ++t)
2386   Объявляет — const int a = tris(0, t), b = tris(1, t), c = tris(2, t);
2387   Записывает в adj[adjOffsets[a] + cursor[a]++] значение b
2388   Записывает в adj[adjOffsets[a] + cursor[a]++] значение c
2389   Записывает в adj[adjOffsets[b] + cursor[b]++] значение a
2390   Записывает в adj[adjOffsets[b] + cursor[b]++] значение c
2391   Записывает в adj[adjOffsets[c] + cursor[c]++] значение a
2392   Записывает в adj[adjOffsets[c] + cursor[c]++] значение b
2394 Объявляет — auto adjBegin = [&](int v) { return adj.data() + adjOffsets[v]; };
2395 Объявляет — auto adjEnd = [&](int v) { return adj.data() + adjOffsets[v + 1]; };
2396 Вызывает LOG_INFO("AdaptNeckSeam: adjacency built ({} verts, {} edges) in {} ms", numCombined, (int)adj.size() / 2, adjTimer.Current())
2403 Объявляет — Timer bfsTimer;
2404 Объявляет — std::vector<char> isSeam(numCombined, 0);
2405 Объявляет — std::vector<char> visited(numCombined, 0);
2406 Объявляет — std::vector<char> inRing(numCombined, 0);
2407 Объявляет — std::vector<int> ringBand;
2408 Вызывает ringBand.reserve(1024)
2409 Объявляет — std::vector<int> frontier;
2410 Перебор — for (int idx : m->neckSeamIndices[0])
2411   Если (idx >= 0 && idx < numCombined && !visited[idx])
2413     Записывает в isSeam[idx] значение 1
2414     Записывает в visited[idx] значение 1
2415     Вызывает frontier.push_back(idx)
2417 Если (frontier.empty())
2417   Завершает вызов без значения
2418 Цикл — for (int r = 0; r < rings; ++r)
2420   Объявляет — std::vector<int> next;
2421   Вызывает next.reserve(frontier.size() * 2)
2422   Перебор — for (int v : frontier)
2423     Цикл — for (const int* p = adjBegin(v); p != adjEnd(v); ++p)
2424       Если (!visited[*p])
2426         Записывает в visited[*p] значение 1
2427         Записывает в inRing[*p] значение 1
2428         Вызывает ringBand.push_back(*p)
2429         Вызывает next.push_back(*p)
2431   Записывает в frontier значение std::move(next)
2433 Объявляет — int faceInBand = 0;
2434 Перебор — for (int v : ringBand)
2434   Если (v < numFace)
2434     Операция — ++faceInBand
2435 Вызывает LOG_INFO("AdaptNeckSeam: BFS done in {} ms — seam verts={} pinned, ring band={} (face={}, body={})", bfsTimer.Current(), (int)std::count(isSeam.begin(), isSeam.end(), (char)1), (int)ringBand.size(), faceInBand, (int)ringBand.size() - faceInBand)
2454 Объявляет — Timer faceTimer;
2457 Объявляет — Eigen::Matrix<float, 3, -1> faceOffset = Eigen::Matrix<float, 3, -1>::Zero(3, numFace);
2458 Если (m->facePatchBlendModel && state.m->faceState)
2460   Объявляет — const Eigen::Matrix<float, 3, -1> faceVertices = m->facePatchBlendModel->DeformedVertices(*state.m->faceState);
2462   Объявляет — const Eigen::Matrix<float, 3, -1>& baseVertices = m->facePatchBlendModel->BaseVertices();
2464   Записывает в faceOffset значение faceVertices - baseVertices
2478 Объявляет — std::vector<char> isFree(numCombined, 0);
2479 Перебор — for (int v : ringBand)
2481   Объявляет — const bool isFaceSide = (v < numFace);
2482   Если (lockSide == SeamLockSide::Face && isFaceSide)
2482     Переходит к следующей итерации — continue;
2483   Если (lockSide == SeamLockSide::Body && !isFaceSide)
2483     Переходит к следующей итерации — continue;
2484   Записывает в isFree[v] значение 1
2486 Если (lockSide == SeamLockSide::None)
2487   Цикл — for (int v = 0; v < numCombined; ++v)
2488     Если (isSeam[v])
2488       Записывает в isFree[v] значение 1
2503 Объявляет — const bool haveVD = (state.m->VertexDeltas.cols() == numCombined);
2504 Объявляет — Eigen::Matrix<float, 3, -1> offsets = Eigen::Matrix<float, 3, -1>::Zero(3, numCombined);
2505 Цикл — for (int v = 0; v < numCombined; ++v)
2507   Если (isFree[v])
2507     Переходит к следующей итерации — continue;
2508   Если (v < numFace)
2510     Записывает в offsets.col(v) значение faceOffset.col(v)
2511     Если (haveVD)
2511       Обновляет offsets.col(v) операцией += с state.m->VertexDeltas.col(v)
2513   Иначе
2513     Если (haveVD)
2515       Записывает в offsets.col(v) значение state.m->VertexDeltas.col(v)
2519 Если (lockSide == SeamLockSide::Body)
2523   Цикл — for (int v = 0; v < numCombined; ++v)
2525     Если (!isSeam[v] || v >= numFace)
2525       Переходит к следующей итерации — continue;
2526     Если (haveVD)
2526       Записывает в offsets.col(v) значение state.m->VertexDeltas.col(v)
2527     Иначе
2527       Вызывает offsets.col(v).setZero()
2531 Объявляет — int freeCount = 0;
2532 Цикл — for (int v = 0; v < numCombined; ++v)
2532   Если (isFree[v])
2532     Операция — ++freeCount
2533 Вызывает LOG_INFO("AdaptNeckSeam: pinned boundary prepared in {} ms (free verts={})", faceTimer.Current(), freeCount)
2545 Объявляет — float omega = laplacianWeight;
2546 Если (omega <= 0.0f || omega >= 2.0f)
2546   Записывает в omega значение 1.5f
2548 Объявляет — const int totalIters = iterations;
2552 Объявляет — std::vector<int> freeList;
2553 Вызывает freeList.reserve(freeCount)
2554 Цикл — for (int v = 0; v < numCombined; ++v)
2554   Если (isFree[v])
2554     Вызывает freeList.push_back(v)
2556 Объявляет — Timer smoothTimer;
2557 Цикл — for (int iter = 0; iter < totalIters; ++iter)
2559   Объявляет — Timer iterTimer;
2560   Объявляет — float maxDelta = 0.0f;
2561   Перебор — for (int v : freeList)
2563     Объявляет — Eigen::Vector3f sum = Eigen::Vector3f::Zero();
2564     Объявляет — int n = 0;
2565     Цикл — for (const int* p = adjBegin(v); p != adjEnd(v); ++p)
2565       Обновляет sum операцией += с offsets.col(*p)
2565       Операция — ++n
2566     Если (n == 0)
2566       Переходит к следующей итерации — continue;
2567     Объявляет — const Eigen::Vector3f avg = sum / float(n);
2568     Объявляет — const Eigen::Vector3f old = offsets.col(v);
2569     Объявляет — const Eigen::Vector3f upd = old + omega * (avg - old);
2570     Записывает в offsets.col(v) значение upd
2571     Объявляет — const float d = (upd - old).norm();
2572     Если (d > maxDelta)
2572       Записывает в maxDelta значение d
2574   Если ((iter + 1) % 10 == 0 || iter + 1 == totalIters)
2575     Вызывает LOG_INFO("AdaptNeckSeam:   iter {}/{} — {} ms, maxDelta={}", iter + 1, totalIters, iterTimer.Current(), maxDelta)
2577 Вызывает LOG_INFO("AdaptNeckSeam: smoothing done in {} ms ({} iters over {} free verts, ω={})", smoothTimer.Current(), totalIters, (int)freeList.size(), omega)
2586 Объявляет — Timer writeTimer;
2587 Записывает в state.m->BodySeamDelta значение Eigen::Matrix<float, 3, -1>::Zero(3, numCombined)
2588 Перебор — for (int v : freeList)
2590   Объявляет — Eigen::Vector3f extra = offsets.col(v);
2591   Если (v < numFace)
2591     Обновляет extra операцией -= с faceOffset.col(v)
2592   Если (haveVD)
2592     Обновляет extra операцией -= с state.m->VertexDeltas.col(v)
2593   Записывает в state.m->BodySeamDelta.col(v) значение extra
2595 Вызывает LOG_INFO("AdaptNeckSeam: BodySeamDelta written in {} ms", writeTimer.Current())
2597 Объявляет — Timer evalTimer;
2598 Вызывает EvaluateState(state)
2599 Вызывает LOG_INFO("AdaptNeckSeam: EvaluateState in {} ms", evalTimer.Current())
2600 Вызывает LOG_INFO("AdaptNeckSeam: total {} ms", totalTimer.Current())
```

<a id="sym-497308"></a>

## BodyShapeEditor::AdaptNeckSeam::__anon849f52d80c02

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2394 · function

```
BodyShapeEditor::AdaptNeckSeam::__anon849f52d80c02(int v)
```

Лямбда AST · строки 2394–2394

```
2394 Захват лямбды — [&]
2394 Возвращает adj.data() + adjOffsets[v]
```

<a id="sym-497309"></a>

## BodyShapeEditor::AdaptNeckSeam::__anon849f52d80d02

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2395 · function

```
BodyShapeEditor::AdaptNeckSeam::__anon849f52d80d02(int v)
```

Лямбда AST · строки 2395–2395

```
2395 Захват лямбды — [&]
2395 Возвращает adj.data() + adjOffsets[v + 1]
```

<a id="sym-497310"></a>

## BodyShapeEditor::SetTargetScaleAndRigidSolve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2603 · function

```
bool BodyShapeEditor::SetTargetScaleAndRigidSolve(State & state,const Eigen::Matrix<float,3,-1> & targetVertices,const BodySolveConfiguration & options)
```

AST · строки 2603–2760

```
2605 Если (targetVertices.cols() == 0)
2607   Возвращает false
2610 Объявляет — Mesh<float> meanMesh = m->rigGeometry->GetMesh(0);
2613 Объявляет — Eigen::Vector3f meanMinCorner = Eigen::Vector3f::Constant(std::numeric_limits<float>::max());
2614 Объявляет — Eigen::Vector3f meanMaxCorner = Eigen::Vector3f::Constant(-std::numeric_limits<float>::max());
2616 Если (options.vertexMask.size() > 0)
2618   Объявляет — bool hasActiveVertices = false;
2619   Цикл — for (int i = 0; i < meanMesh.NumVertices() && i < options.vertexMask.size(); ++i)
2621     Если (options.vertexMask[i] > 0.0f)
2623       Записывает в meanMinCorner значение meanMinCorner.cwiseMin(meanMesh.Vertices().col(i))
2624       Записывает в meanMaxCorner значение meanMaxCorner.cwiseMax(meanMesh.Vertices().col(i))
2625       Записывает в hasActiveVertices значение true
2630   Если (!hasActiveVertices)
2632     Записывает в meanMinCorner значение meanMesh.Vertices().rowwise().minCoeff()
2633     Записывает в meanMaxCorner значение meanMesh.Vertices().rowwise().maxCoeff()
2636 Иначе
2638   Записывает в meanMinCorner значение meanMesh.Vertices().rowwise().minCoeff()
2639   Записывает в meanMaxCorner значение meanMesh.Vertices().rowwise().maxCoeff()
2643 Объявляет — Eigen::Vector3f targetMinCorner = targetVertices.rowwise().minCoeff();
2644 Объявляет — Eigen::Vector3f targetMaxCorner = targetVertices.rowwise().maxCoeff();
2646 Объявляет — float uniformScale = 1.0f;
2648 Если (std::abs(meanMaxCorner.y() - meanMinCorner.y()) < scaleTolerence || std::abs(targetMaxCorner.y() - targetMinCorner.y()) < scaleTolerence)
2651   Возвращает false
2653 Объявляет — float meanHeight = meanMaxCorner.y() - meanMinCorner.y();
2654 Объявляет — float targetHeight = targetMaxCorner.y() - targetMinCorner.y();
2655 Записывает в uniformScale значение targetHeight / meanHeight
2657 Записывает в state.m->ScaleFactor значение uniformScale
2661 Объявляет — Eigen::Vector3f meanBBoxCenter = (meanMinCorner + meanMaxCorner) * 0.5f * uniformScale;
2662 Объявляет — Eigen::Vector3f targetBBoxCenter = (targetMinCorner + targetMaxCorner) * 0.5f;
2665 Объявляет — auto poseLogic = m->poseLogic->Clone();
2667 Объявляет — BoundedVectorVariable<float> pose{ state.m->GuiControls };
2668 Объявляет — Context<float> context{};
2669 Объявляет — GaussNewtonSolver<float> solver;
2671 Объявляет — std::vector<int> constantIndices;
2672 Объявляет — const auto& controlNames = poseLogic->GuiControlNames();
2673 Цикл — for (int i = 0; i < controlNames.size(); ++i)
2675   Объявляет — const std::string& name = controlNames[i];
2676   Если (!name.starts_with("pose_rigid_root.tx") && !name.starts_with("pose_rigid_root.ty") && !name.starts_with("pose_rigid_root.tz"))
2680     Вызывает constantIndices.push_back(i)
2683 Вызывает pose.MakeIndividualIndicesConstant(constantIndices)
2685 Объявляет — std::function<Cost<float>(Context<float>*)> costFunction = [&](Context<float>* context) { Cost<float> cost; const DiffData<float> guiControls = pose.Evaluate(context); const DiffData<float> rawControls = poseLogic->EvaluateRawControls(guiControls); const DiffData<float> joints = poseLogic->EvaluateJoints(0, rawControls); // Extract root translation from joints Eigen::Vector3f rootTranslation = Eigen::Vector3f::Zero(); const int rootJointIndex = 0; if (joints.Size() >= (rootJointIndex + 1) * 6) { rootTranslation.x() = joints.Value()[rootJointIndex * 6 + 0]; rootTranslation.y() = joints.Value()[rootJointIndex * 6 + 1]; rootTranslation.z() = joints.Value()[rootJointIndex * 6 + 2]; } // Scale the root translation to match the scaled bbox center Eigen::Vector3f scaledRootTranslation = rootTranslation * uniformScale; // Transform the bbox center by scaled root translation Eigen::Vector3f transformedCenter = meanBBoxCenter + scaledRootTranslation; // Compute residual: difference between transformed center and target center Vector<float> residual = transformedCenter - targetBBoxCenter; DiffData<float> residualDiffData(residual); if (joints.HasJacobian()) { // Build jacobian: d(transformedCenter)/d(controls) = uniformScale * d(rootTranslation)/d(controls) const int txParamIndex = rootJointIndex * 6 + 0; const int tyParamIndex = rootJointIndex * 6 + 1; const int tzParamIndex = rootJointIndex * 6 + 2; SparseMatrixConstPtr<float> jointsJacPtr = joints.Jacobian().AsSparseMatrix(); const SparseMatrix<float>& jointsJac = *jointsJacPtr; SparseMatrix<float> centerJacobian(3, joints.Jacobian().Cols()); std::vector<Eigen::Triplet<float>> triplets; for (SparseMatrix<float>::InnerIterator it(jointsJac, txParamIndex); it; ++it) { triplets.push_back(Eigen::Triplet<float>(0, it.col(), it.value() * uniformScale)); } for (SparseMatrix<float>::InnerIterator it(jointsJac, tyParamIndex); it; ++it) { triplets.push_back(Eigen::Triplet<float>(1, it.col(), it.value() * uniformScale)); } for (SparseMatrix<float>::InnerIterator it(jointsJac, tzParamIndex); it; ++it) { triplets.push_back(Eigen::Triplet<float>(2, it.col(), it.value() * uniformScale)); } centerJacobian.setFromTriplets(triplets.begin(), triplets.end()); auto jacobianPtr = std::make_shared<SparseJacobian<float>>( std::make_shared<SparseMatrix<float>>(centerJacobian), 0); residualDiffData.SetJacobianPtr(jacobianPtr); } cost.Add(std::move(residualDiffData), 1.0f, "rigid_translation", true); return cost; };
2748 Объявляет — GaussNewtonSolver<float>::Settings solverSettings;
2749 Записывает в solverSettings.iterations значение 1
2750 Записывает в solverSettings.reg значение 1e-4f
2751 Записывает в solverSettings.maxLineSearchIterations значение 10
2752 Записывает в solverSettings.residualErrorStoppingCriterion значение 0.01f
2753 Записывает в solverSettings.predictionReductionStoppingCriterion значение 0.01f
2754 Вызывает solver.Solve(costFunction, context, solverSettings)
2756 Записывает в state.m->GuiControls значение pose.Value()
2757 Записывает в state.m->GuiControlsPrior значение state.m->GuiControls
2758 Вызывает EvaluateState(state)
2759 Возвращает true
```

<a id="sym-497311"></a>

## BodyShapeEditor::SetTargetScaleAndRigidSolve::__anon849f52d80e02

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2686 · function

```
BodyShapeEditor::SetTargetScaleAndRigidSolve::__anon849f52d80e02(Context<float>* context)
```

Лямбда AST · строки 2686–2746

```
2685 Захват лямбды — [&]
2687 Объявляет — Cost<float> cost;
2688 Объявляет — const DiffData<float> guiControls = pose.Evaluate(context);
2689 Объявляет — const DiffData<float> rawControls = poseLogic->EvaluateRawControls(guiControls);
2690 Объявляет — const DiffData<float> joints = poseLogic->EvaluateJoints(0, rawControls);
2693 Объявляет — Eigen::Vector3f rootTranslation = Eigen::Vector3f::Zero();
2694 Объявляет — const int rootJointIndex = 0;
2695 Если (joints.Size() >= (rootJointIndex + 1) * 6)
2697   Записывает в rootTranslation.x() значение joints.Value()[rootJointIndex * 6 + 0]
2698   Записывает в rootTranslation.y() значение joints.Value()[rootJointIndex * 6 + 1]
2699   Записывает в rootTranslation.z() значение joints.Value()[rootJointIndex * 6 + 2]
2703 Объявляет — Eigen::Vector3f scaledRootTranslation = rootTranslation * uniformScale;
2706 Объявляет — Eigen::Vector3f transformedCenter = meanBBoxCenter + scaledRootTranslation;
2709 Объявляет — Vector<float> residual = transformedCenter - targetBBoxCenter;
2711 Объявляет — DiffData<float> residualDiffData(residual);
2712 Если (joints.HasJacobian())
2715   Объявляет — const int txParamIndex = rootJointIndex * 6 + 0;
2716   Объявляет — const int tyParamIndex = rootJointIndex * 6 + 1;
2717   Объявляет — const int tzParamIndex = rootJointIndex * 6 + 2;
2719   Объявляет — SparseMatrixConstPtr<float> jointsJacPtr = joints.Jacobian().AsSparseMatrix();
2720   Объявляет — const SparseMatrix<float>& jointsJac = *jointsJacPtr;
2722   Объявляет — SparseMatrix<float> centerJacobian(3, joints.Jacobian().Cols());
2723   Объявляет — std::vector<Eigen::Triplet<float>> triplets;
2725   Цикл — for (SparseMatrix<float>::InnerIterator it(jointsJac, txParamIndex); it; ++it)
2727     Вызывает triplets.push_back(Eigen::Triplet<float>(0, it.col(), it.value() * uniformScale))
2729   Цикл — for (SparseMatrix<float>::InnerIterator it(jointsJac, tyParamIndex); it; ++it)
2731     Вызывает triplets.push_back(Eigen::Triplet<float>(1, it.col(), it.value() * uniformScale))
2733   Цикл — for (SparseMatrix<float>::InnerIterator it(jointsJac, tzParamIndex); it; ++it)
2735     Вызывает triplets.push_back(Eigen::Triplet<float>(2, it.col(), it.value() * uniformScale))
2738   Вызывает centerJacobian.setFromTriplets(triplets.begin(), triplets.end())
2739   Объявляет — auto jacobianPtr = std::make_shared<SparseJacobian<float>>( std::make_shared<SparseMatrix<float>>(centerJacobian), 0);
2741   Вызывает residualDiffData.SetJacobianPtr(jacobianPtr)
2744 Вызывает cost.Add(std::move(residualDiffData), 1.0f, "rigid_translation", true)
2745 Возвращает cost
```

<a id="sym-497312"></a>

## BodyShapeEditor::AlignToTargetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2762 · function

```
void BodyShapeEditor::AlignToTargetMesh(State & state,const BodyShapeEditorTarget & target)
```

AST · строки 2762–2986

```
2764 Операция — using MeshSlot = BodyShapeEditorTarget::MeshSlot;
2766 Объявляет — auto targetMeshPtr = target.PrimaryMesh();
2767 Объявляет — auto landmarks2D = target.Landmarks2D();
2769 Объявляет — const bool hasHead = target.HasMesh(MeshSlot::Head);
2770 Объявляет — const bool hasBody = target.HasMesh(MeshSlot::Body);
2771 Объявляет — const bool hasCombined = target.HasMesh(MeshSlot::Combined);
2772 Объявляет — const bool headOnly = hasHead && !hasBody && !hasCombined;
2774 Объявляет — auto nVerts = [&](MeshSlot s) { return target.HasMesh(s) ? (int)target.MeshFor(s)->NumVertices() : 0; };
2777 Объявляет — const char* decidedBranch = headOnly ? "head-only" : hasCombined ? "combined" : (hasHead && hasBody) ? "head+body" : hasBody ? "body-only" : "unknown";
2782 Вызывает LOG_INFO("AlignToTargetMesh: BEGIN slots=[head={}v body={}v combined={}v] landmarks2D={} keypoints={} -> branch='{}'", nVerts(MeshSlot::Head), nVerts(MeshSlot::Body), nVerts(MeshSlot::Combined), target.Landmarks2D() ? "yes" : "no", (int)target.Keypoints().size(), decidedBranch)
2789 Объявляет — const auto& controlNames = GetGuiControlNames();
2790 Объявляет — Eigen::VectorXf controls = state.GetGuiControls();
2791 Цикл — for (int i = 0; i < (int)controlNames.size(); ++i)
2792   Если (controlNames[i].find("pose_rigid_") != std::string::npos)
2793     Записывает в controls[i] значение 0.0f
2794 Вызывает state.SetGuiControls(controls)
2795 Записывает в state.m->ScaleFactor значение 1.0f
2796 Вызывает EvaluateState(state)
2800 Объявляет — const auto& controlNames = GetGuiControlNames();
2801 Объявляет — Eigen::VectorXf guiControls = state.GetGuiControls();
2802 Объявляет — auto setControl = [&](const std::string& name, float value) { auto it = std::find(controlNames.begin(), controlNames.end(), name); if (it != controlNames.end()) guiControls[int(it - controlNames.begin())] = value; else LOG_WARNING("AlignToTargetMesh: control not found: {}", name); };
2809 Объявляет — auto applyRootT = [&](const Eigen::Vector3f& t_root) { const Eigen::Vector3f controlT = t_root / 100.0f; // joint-matrix weight setControl("pose_rigid_root.tx", controlT.x()); setControl("pose_rigid_root.ty", controlT.y()); setControl("pose_rigid_root.tz", controlT.z()); };
2815 Объявляет — auto applyPelvisEuler = [&](const Eigen::Vector3f& euler) { setControl("pose_rigid_pelvis.rx", euler.x()); setControl("pose_rigid_pelvis.ry", euler.y()); setControl("pose_rigid_pelvis.rz", euler.z()); };
2820 Объявляет — auto finish = [&]() { state.SetGuiControls(guiControls); state.m->GuiControlsPrior = state.m->GuiControls; EvaluateState(state); LOG_INFO("AlignToTargetMesh: DONE"); };
2829 Если (headOnly)
2831   Если (!landmarks2D || !targetMeshPtr)
2833     Вызывает LOG_WARNING("AlignToTargetMesh: head-only but no landmarks/mesh, skipping")
2834     Завершает вызов без значения
2836   Объявляет — const Eigen::Matrix<float, 3, -1>& meshVerts = state.GetMesh(0).Vertices();
2838   Объявляет — std::map<std::string, Eigen::Vector3f> rigLm;
2839   Объявляет — std::map<std::string, std::vector<Eigen::Vector3f>> rigCurves;
2840   Объявляет — const auto& meshLm = landmarks2D->GetMeshLandmarks();
2841   Перебор — for (const auto& [n, bc] : meshLm.LandmarksBarycentricCoordinates())
2842     Записывает в rigLm[n] значение bc.template Evaluate<3>(meshVerts)
2843   Перебор — for (const auto& [n, bcv] : meshLm.MeshCurvesBarycentricCoordinates())
2845     Объявляет — auto& arr = rigCurves[n];
2845     Вызывает arr.reserve(bcv.size())
2846     Перебор — for (const auto& bc : bcv)
2846       Вызывает arr.push_back(bc.template Evaluate<3>(meshVerts))
2849   Объявляет — std::vector<Eigen::Vector3f> srcPts, tgtPts;
2850   Перебор — for (const auto& [lmInst, cam] : landmarks2D->GetTargetLandmarks())
2852     Объявляет — const auto lmTri = TriangulateLandmarksViaAABB(cam, lmInst, *targetMeshPtr);
2853     Перебор — for (const auto& [n, srcPt] : rigLm)
2855       Объявляет — auto it = lmTri.find(n);
2856       Если (it != lmTri.end() && it->second.second)
2857         Вызывает srcPts.push_back(srcPt)
2857         Вызывает tgtPts.push_back(it->second.first)
2859     Объявляет — const auto cTri = TriangulateCurvesViaAABB(cam, lmInst, *targetMeshPtr);
2860     Перебор — for (const auto& [n, srcCurve] : rigCurves)
2862       Объявляет — auto it = cTri.find(n);
2863       Если (it == cTri.end())
2863         Переходит к следующей итерации — continue;
2864       Объявляет — const auto& [tgtCurve, valid] = it->second;
2865       Объявляет — const int N = std::min((int)srcCurve.size(), (int)tgtCurve.cols());
2866       Цикл — for (int i = 0; i < N; ++i)
2867         Если (i < (int)valid.size() && valid[i])
2868           Вызывает srcPts.push_back(srcCurve[i])
2868           Вызывает tgtPts.push_back(tgtCurve.col(i))
2871   Вызывает LOG_INFO("AlignToTargetMesh[head]: correspondences = {}", srcPts.size())
2872   Если (srcPts.size() < 3)
2874     Вызывает LOG_WARNING("AlignToTargetMesh[head]: insufficient correspondences")
2875     Завершает вызов без значения
2878   Объявляет — Eigen::Matrix<float, 3, -1> srcMat(3, (int)srcPts.size());
2879   Объявляет — Eigen::Matrix<float, 3, -1> tgtMat(3, (int)tgtPts.size());
2880   Цикл — for (int i = 0; i < (int)srcPts.size(); ++i)
2881     Записывает в srcMat.col(i) значение srcPts[i]
2881     Записывает в tgtMat.col(i) значение tgtPts[i]
2883   Объявляет — auto [scale, affine] = Procrustes<float, 3>::AlignRigidAndScale(srcMat, tgtMat, true);
2884   Если (scale < 1e-6f)
2886     Вызывает LOG_WARNING("AlignToTargetMesh[head]: degenerate scale {}", scale)
2887     Завершает вызов без значения
2889   Объявляет — const Eigen::Matrix3f R = affine.Linear();
2890   Объявляет — const Eigen::Vector3f t = affine.Translation();
2892   Записывает в state.m->ScaleFactor значение scale
2893   Объявляет — const Eigen::Vector3f pelvisPos = state.GetJointBindMatrices()[1].translation();
2894   Объявляет — const Eigen::Matrix3f pelvisBind = state.GetJointBindMatrices()[1].linear();
2895   Объявляет — const Eigen::Vector3f t_root = t / scale + (R - Eigen::Matrix3f::Identity()) * pelvisPos;
2896   Объявляет — const Eigen::Matrix3f pelvisLocalRot = pelvisBind.transpose() * R * pelvisBind;
2897   Объявляет — const Eigen::Vector3f pelvisEuler = RotationMatrixToEulerXYZ<float>(pelvisLocalRot);
2898   Вызывает applyRootT(t_root)
2899   Вызывает applyPelvisEuler(pelvisEuler)
2900   Вызывает LOG_INFO("AlignToTargetMesh[head]: scale={} pelvisEuler=({},{},{}) t_root=({},{},{})", scale, pelvisEuler.x(), pelvisEuler.y(), pelvisEuler.z(), t_root.x(), t_root.y(), t_root.z())
2903   Вызывает finish()
2904   Завершает вызов без значения
2913 Если (!targetMeshPtr)
2915   Вызывает LOG_WARNING("AlignToTargetMesh: no target mesh, skipping")
2916   Завершает вызов без значения
2919 Объявляет — const bool bodyOnly = hasBody && !hasHead && !hasCombined;
2920 Объявляет — const bool isFullBody = hasCombined || (hasHead && hasBody);
2921 Объявляет — const char* regionTag = bodyOnly ? "body" : (hasCombined ? "combined" : "head+body");
2923 Объявляет — const Eigen::Matrix<float, 3, -1>& rigVerts = m->rigGeometry->GetMesh(0).Vertices();
2924 Объявляет — const int bodyStart = isFullBody ? 0 : m->numFaceVertices;
2925 Объявляет — float rigMinX = std::numeric_limits<float>::max(), rigMaxX = -std::numeric_limits<float>::max();
2926 Объявляет — float rigMinY = std::numeric_limits<float>::max(), rigMaxY = -std::numeric_limits<float>::max();
2927 Объявляет — float rigMinZ = std::numeric_limits<float>::max(), rigMaxZ = -std::numeric_limits<float>::max();
2928 Цикл — for (int i = bodyStart; i < (int)rigVerts.cols(); ++i)
2930   Объявляет — const float x = rigVerts(0, i), y = rigVerts(1, i), z = rigVerts(2, i);
2931   Если (x < rigMinX)
2931     Записывает в rigMinX значение x
2931   Если (x > rigMaxX)
2931     Записывает в rigMaxX значение x
2932   Если (y < rigMinY)
2932     Записывает в rigMinY значение y
2932   Если (y > rigMaxY)
2932     Записывает в rigMaxY значение y
2933   Если (z < rigMinZ)
2933     Записывает в rigMinZ значение z
2933   Если (z > rigMaxZ)
2933     Записывает в rigMaxZ значение z
2935 Объявляет — const float rigH = rigMaxY - rigMinY;
2940 Объявляет — float tgtMinX = std::numeric_limits<float>::max(), tgtMaxX = -std::numeric_limits<float>::max();
2941 Объявляет — float tgtMinY = std::numeric_limits<float>::max(), tgtMaxY = -std::numeric_limits<float>::max();
2942 Объявляет — float tgtMinZ = std::numeric_limits<float>::max(), tgtMaxZ = -std::numeric_limits<float>::max();
2943 Объявляет — auto accumulate = [&](const Mesh<float>& m) { const auto& v = m.Vertices(); tgtMinX = std::min(tgtMinX, v.row(0).minCoeff()); tgtMaxX = std::max(tgtMaxX, v.row(0).maxCoeff()); tgtMinY = std::min(tgtMinY, v.row(1).minCoeff()); tgtMaxY = std::max(tgtMaxY, v.row(1).maxCoeff()); tgtMinZ = std::min(tgtMinZ, v.row(2).minCoeff()); tgtMaxZ = std::max(tgtMaxZ, v.row(2).maxCoeff()); };
2949 Если (hasCombined)
2949   Вызывает accumulate(*target.MeshFor(MeshSlot::Combined))
2950 Иначе
2951   Если (hasHead)
2951     Вызывает accumulate(*target.MeshFor(MeshSlot::Head))
2952   Если (hasBody)
2952     Вызывает accumulate(*target.MeshFor(MeshSlot::Body))
2954 Объявляет — const float tgtH = tgtMaxY - tgtMinY;
2956 Если (rigH < 1e-4f || tgtH < 1e-4f)
2958   Вызывает LOG_WARNING("AlignToTargetMesh: degenerate height (rigH={}, tgtH={})", rigH, tgtH)
2959   Завершает вызов без значения
2961 Объявляет — const float scale = tgtH / rigH;
2962 Записывает в state.m->ScaleFactor значение scale
2963 Вызывает LOG_INFO("AlignToTargetMesh[{}]: Y-bbox scale rigH={} tgtH={} -> s={}", regionTag, rigH, tgtH, scale)
2972 Объявляет — Eigen::Vector3f t_world;
2973 Записывает в t_world.x() значение 0.5f * (tgtMinX + tgtMaxX) - scale * 0.5f * (rigMinX + rigMaxX)
2974 Записывает в t_world.y() значение tgtMinY - scale * rigMinY
2975 Записывает в t_world.z() значение 0.5f * (tgtMinZ + tgtMaxZ) - scale * 0.5f * (rigMinZ + rigMaxZ)
2976 Вызывает LOG_INFO("AlignToTargetMesh[{}]: translation from bbox (minY + centreXZ)", regionTag)
2980 Объявляет — const Eigen::Vector3f t_root = t_world / scale;
2981 Вызывает applyRootT(t_root)
2982 Вызывает applyPelvisEuler(Eigen::Vector3f::Zero())
2983 Вызывает LOG_INFO("AlignToTargetMesh[{}]: scale={} t_root=({},{},{})", regionTag, scale, t_root.x(), t_root.y(), t_root.z())
2985 Вызывает finish()
```

<a id="sym-497313"></a>

## BodyShapeEditor::AlignToTargetMesh::__anon849f52d80f02

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2774 · function

```
BodyShapeEditor::AlignToTargetMesh::__anon849f52d80f02(MeshSlot s)
```

Лямбда AST · строки 2774–2776

```
2774 Захват лямбды — [&]
2775 Возвращает target.HasMesh(s) ? (int)target.MeshFor(s)->NumVertices() : 0
```

<a id="sym-497314"></a>

## BodyShapeEditor::AlignToTargetMesh::__anon849f52d81002

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2802 · function

```
BodyShapeEditor::AlignToTargetMesh::__anon849f52d81002(const std::string& name, float value)
```

Лямбда AST · строки 2802–2808

```
2802 Захват лямбды — [&]
2803 Объявляет — auto it = std::find(controlNames.begin(), controlNames.end(), name);
2804 Если (it != controlNames.end())
2805   Записывает в guiControls[int(it - controlNames.begin())] значение value
2806 Иначе
2807   Вызывает LOG_WARNING("AlignToTargetMesh: control not found: {}", name)
```

<a id="sym-497315"></a>

## BodyShapeEditor::AlignToTargetMesh::__anon849f52d81102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2809 · function

```
BodyShapeEditor::AlignToTargetMesh::__anon849f52d81102(const Eigen::Vector3f& t_root)
```

Лямбда AST · строки 2809–2814

```
2809 Захват лямбды — [&]
2810 Объявляет — const Eigen::Vector3f controlT = t_root / 100.0f;
2811 Вызывает setControl("pose_rigid_root.tx", controlT.x())
2812 Вызывает setControl("pose_rigid_root.ty", controlT.y())
2813 Вызывает setControl("pose_rigid_root.tz", controlT.z())
```

<a id="sym-497316"></a>

## BodyShapeEditor::AlignToTargetMesh::__anon849f52d81202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2815 · function

```
BodyShapeEditor::AlignToTargetMesh::__anon849f52d81202(const Eigen::Vector3f& euler)
```

Лямбда AST · строки 2815–2819

```
2815 Захват лямбды — [&]
2816 Вызывает setControl("pose_rigid_pelvis.rx", euler.x())
2817 Вызывает setControl("pose_rigid_pelvis.ry", euler.y())
2818 Вызывает setControl("pose_rigid_pelvis.rz", euler.z())
```

<a id="sym-497317"></a>

## BodyShapeEditor::AlignToTargetMesh::__anon849f52d81302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2820 · function

```
BodyShapeEditor::AlignToTargetMesh::__anon849f52d81302()
```

Лямбда AST · строки 2820–2825

```
2820 Захват лямбды — [&]
2821 Вызывает state.SetGuiControls(guiControls)
2822 Записывает в state.m->GuiControlsPrior значение state.m->GuiControls
2823 Вызывает EvaluateState(state)
2824 Вызывает LOG_INFO("AlignToTargetMesh: DONE")
```

<a id="sym-497318"></a>

## BodyShapeEditor::AlignToTargetMesh::__anon849f52d81402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2943 · function

```
BodyShapeEditor::AlignToTargetMesh::__anon849f52d81402(const Mesh<float>& m)
```

Лямбда AST · строки 2943–2948

```
2943 Захват лямбды — [&]
2944 Объявляет — const auto& v = m.Vertices();
2945 Записывает в tgtMinX значение std::min(tgtMinX, v.row(0).minCoeff())
2945 Записывает в tgtMaxX значение std::max(tgtMaxX, v.row(0).maxCoeff())
2946 Записывает в tgtMinY значение std::min(tgtMinY, v.row(1).minCoeff())
2946 Записывает в tgtMaxY значение std::max(tgtMaxY, v.row(1).maxCoeff())
2947 Записывает в tgtMinZ значение std::min(tgtMinZ, v.row(2).minCoeff())
2947 Записывает в tgtMaxZ значение std::max(tgtMaxZ, v.row(2).maxCoeff())
```

<a id="sym-497319"></a>

## BodyShapeEditor::SolveForArbitraryMeshWithICP

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 2988 · function

```
Vector<float> BodyShapeEditor::SolveForArbitraryMeshWithICP(State & state,const BodyShapeEditorTarget & target,const BodySolveConfiguration & options,const std::vector<int> & lockedControlIndices,IterationFunc iterationFunc)
```

AST · строки 2988–3593

```
2995 Объявляет — Timer solveTimer;
2997 Объявляет — auto targetMeshPtr = target.PrimaryMesh();
2998 Если (!targetMeshPtr)
3000   Вызывает LOG_ERROR("SolveForArbitraryMeshWithICP: No target mesh provided")
3001   Возвращает state.m->GuiControls
3004 Объявляет — float uniformScale = state.m->ScaleFactor;
3005 Объявляет — const auto& keypointCorrespondences = target.Keypoints();
3006 Объявляет — const auto& jointCorrespondences = target.Joints();
3007 Объявляет — const auto& viewportConstraints2D = target.Viewports();
3008 Объявляет — auto landmarks2DShared = target.Landmarks2D();
3009 Объявляет — auto* landmarkConstraints2D = landmarks2DShared.get();
3010 Вызывает UpdateLandmarkConstraintsConfig(landmarkConstraints2D, options)
3012 Объявляет — auto poseGeometry = m->rigGeometry->Clone();
3013 Объявляет — auto poseLogic = m->poseLogic->Clone();
3014 Вызывает state.m->VertexDeltas.setZero()
3016 Объявляет — WeightSchedule normalCompatSchedule = LoadWeightSchedule(options.body, "normalCompat");
3017 Объявляет — WeightSchedule joint2DSchedule = LoadWeightSchedule(options.body, "joint2D");
3029 Операция — using MeshSlot = BodyShapeEditorTarget::MeshSlot;
3030 Операция — struct IcpSlot { std::shared_ptr<const Mesh<float>> mesh; Eigen::VectorXf regionMask; // empty = no region restriction (rig side) Eigen::VectorXf targetWeights; // non-degenerate mask, per target vertex const char* tag; }
3036 Объявляет — std::vector<IcpSlot> icpSlots;
3037 Объявляет — auto nVertsSlot = [&](MeshSlot s) { return target.HasMesh(s) ? (int)target.MeshFor(s)->NumVertices() : 0; };
3040 Объявляет — const int totalRigVerts = m->rigGeometry->GetMesh(0).NumVertices();
3041 Вызывает LOG_INFO("SolveForArbitraryMeshWithICP: target slots=[head={}v body={}v combined={}v] rigVerts={} numFaceVertices={} stepMask.size={} icpWeight={}", nVertsSlot(MeshSlot::Head), nVertsSlot(MeshSlot::Body), nVertsSlot(MeshSlot::Combined), totalRigVerts, m->numFaceVertices, (int)options.vertexMask.size(), options.body["icp"].Value<float>())
3046 Объявляет — const char* resolution = "none";
3047 Если (target.HasMesh(MeshSlot::Combined))
3049   Вызывает icpSlots.push_back({ target.MeshFor(MeshSlot::Combined), {}, target.NonDegenerateMaskFor(MeshSlot::Combined), "combined" })
3053   Записывает в resolution значение "single-combined"
3055 Иначе
3055   Если (target.HasMesh(MeshSlot::Head) && target.HasMesh(MeshSlot::Body))
3057     Объявляет — const int faceEnd = std::min(m->numFaceVertices, totalRigVerts);
3058     Объявляет — Eigen::VectorXf headMask = Eigen::VectorXf::Zero(totalRigVerts);
3059     Вызывает headMask.head(faceEnd).setOnes()
3060     Объявляет — Eigen::VectorXf bodyMask = Eigen::VectorXf::Zero(totalRigVerts);
3061     Вызывает bodyMask.tail(totalRigVerts - faceEnd).setOnes()
3062     Вызывает icpSlots.push_back({ target.MeshFor(MeshSlot::Head), std::move(headMask), target.NonDegenerateMaskFor(MeshSlot::Head), "head" })
3066     Вызывает icpSlots.push_back({ target.MeshFor(MeshSlot::Body), std::move(bodyMask), target.NonDegenerateMaskFor(MeshSlot::Body), "body" })
3070     Записывает в resolution значение "dual-head+body"
3072   Иначе
3075     Объявляет — Eigen::VectorXf primaryMask;
3076     Цикл — for (int s = 0; s < (int)BodyShapeEditorTarget::MeshSlot::Combined + 1; ++s)
3078       Объявляет — const auto slot = static_cast<MeshSlot>(s);
3079       Если (target.MeshFor(slot) == targetMeshPtr)
3079         Записывает в primaryMask значение target.NonDegenerateMaskFor(slot)
3079         Выходит из ближайшего цикла или switch — break;
3081     Вызывает icpSlots.push_back({ targetMeshPtr, {}, std::move(primaryMask), "primary" })
3082     Записывает в resolution значение "single-primary"
3084 Вызывает LOG_INFO("SolveForArbitraryMeshWithICP: resolved target = '{}' ({} ICP slot{})", resolution, (int)icpSlots.size(), icpSlots.size() == 1 ? "" : "s")
3087 Объявляет — std::vector<std::unique_ptr<ICPConstraints<float>>> icps;
3088 Объявляет — std::optional<Configuration> icpConfig;
3089 Если ((options.body["icp"].Value<float>() > 0.0f))
3091   Перебор — for (const auto& slot : icpSlots)
3093     Если (!slot.mesh)
3093       Переходит к следующей итерации — continue;
3094     Объявляет — auto icp = std::make_unique<ICPConstraints<float>>();
3095     Вызывает icp->SetTargetMesh(*slot.mesh)
3099     Если (slot.targetWeights.size() == (int)slot.mesh->NumVertices())
3100       Вызывает icp->SetTargetWeights(slot.targetWeights)
3101     Если (!icpConfig)
3101       Записывает в icpConfig значение icp->GetConfiguration()
3102     Записывает в (*icpConfig)["geometryWeight"] значение options.body["icp"].Value<float>()
3103     Записывает в (*icpConfig)["point2point"] значение 0.0f
3104     Записывает в (*icpConfig)["normalIncompatibilityThreshold"] значение normalCompatSchedule.start
3105     Записывает в (*icpConfig)["minimumDistanceThreshold"] значение options.body["icpTol"].Value<float>()
3106     Вызывает icp->SetConfiguration(*icpConfig)
3111     Объявляет — Eigen::VectorXf searchMask;
3112     Если (slot.regionMask.size() > 0 && options.vertexMask.size() == slot.regionMask.size())
3113       Записывает в searchMask значение slot.regionMask.array() * options.vertexMask.array()
3114     Иначе
3114       Если (slot.regionMask.size() > 0)
3115         Записывает в searchMask значение slot.regionMask
3116       Иначе
3116         Если (options.vertexMask.size() > 0)
3117           Записывает в searchMask значение options.vertexMask
3118     Если (searchMask.size() > 0)
3119       Вызывает icp->SetCorrespondenceSearchVertexWeights(VertexWeights<float>(searchMask))
3121     Объявляет — const int activeRigVerts = (searchMask.size() > 0) ? (int)(searchMask.array() > 0.0f).count() : totalRigVerts;
3124     Вызывает LOG_INFO("SolveForArbitraryMeshWithICP: ICP slot='{}' targetVerts={} rigVertsActive={}/{} regionMask={} stepMask={}", slot.tag, (int)slot.mesh->NumVertices(), activeRigVerts, totalRigVerts, slot.regionMask.size() > 0 ? "yes" : "no", options.vertexMask.size() > 0 ? "yes" : "no")
3129     Вызывает icps.push_back(std::move(icp))
3132 Объявляет — const bool hasIcp = !icps.empty();
3134 Объявляет — auto startsWith = [](const std::vector<std::string>& prefixes, const std::vector<std::string>& names) { std::vector<int> result; for (int i = 0; i < (int)names.size(); ++i) { const auto& name = names[i]; for (const auto& prefix : prefixes) { if (name.starts_with(prefix)) { result.push_back(i); break; } } } return result; };
3151 Объявляет — BoundedVectorVariable<float> pose{ state.m->GuiControls };
3153 Объявляет — Vector<float> symControlsInit = m->symControls->GuiToSymmetricControls(state.m->GuiControls);
3154 Объявляет — BoundedVectorVariable<float> symPose{ symControlsInit };
3156 Объявляет — Eigen::VectorXf scaleInit(1);
3157 Записывает в scaleInit[0] значение uniformScale
3158 Объявляет — VectorVariable<float> scaleVar(scaleInit);
3159 Если (options.lockScale)
3164   Вызывает scaleVar.MakeConstant()
3165   Вызывает LOG_INFO("SolveForArbitraryMeshWithICP: lockScale=true, scaleVar pinned at {}", uniformScale)
3168 Объявляет — Context<float> context{};
3169 Объявляет — GaussNewtonSolver<float> solver;
3170 Объявляет — std::vector<int> constantIndices{};
3171 Объявляет — const bool useSymmetry = options.body["symmetry"].Value<bool>();
3174 Объявляет — const auto targetJointRotations = target.JointRotations();
3175 Если (targetJointRotations.size() == static_cast<std::size_t>(m->rigGeometry->NumJoints()) * 3u)
3177   Объявляет — Vector<float> poseWithLockedValues = pose.Value();
3179   Объявляет — const auto& jointHierarchy = m->rigGeometry->GetJointParentIndices();
3180   Объявляет — const auto getJointParent = [&jointHierarchy](std::uint16_t jointIndex) { return jointHierarchy[jointIndex]; };
3185   Объявляет — const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& jointMatrices = state.GetJointBindMatrices();
3186   Объявляет — std::vector<float> jointRotations;
3187   Вызывает jointRotations.resize(m->rigGeometry->NumJoints() * 3)
3189   Цикл — for (std::uint16_t jointIndex = 0; jointIndex < m->rigGeometry->NumJoints(); jointIndex++)
3191     Объявляет — Eigen::Transform<float, 3, Eigen::Affine> localTransform;
3192     Объявляет — const int parentJointIndex = getJointParent(jointIndex);
3193     Если (parentJointIndex >= 0)
3195       Объявляет — auto parentTransform = jointMatrices[parentJointIndex];
3196       Записывает в localTransform значение parentTransform.inverse() * jointMatrices[jointIndex]
3198     Иначе
3200       Записывает в localTransform значение jointMatrices[jointIndex]
3203     Объявляет — Eigen::Matrix<float, 3, 3> InJointRotation = EulerXYZ(targetJointRotations[jointIndex * 3 + 0], targetJointRotations[jointIndex * 3 + 1], targetJointRotations[jointIndex * 3 + 2]);
3204     Объявляет — Eigen::Vector3f euler = RotationMatrixToEulerXYZ<float>(localTransform.linear().inverse() * InJointRotation);
3205     Записывает в jointRotations[jointIndex * 3 + 0] значение euler[0]
3206     Записывает в jointRotations[jointIndex * 3 + 1] значение euler[1]
3207     Записывает в jointRotations[jointIndex * 3 + 2] значение euler[2]
3210   Перебор — for (auto ji : m->jointEstimator.CoreJoints())
3212     Если (ji < 2)
3212       Переходит к следующей итерации — continue;
3214     Объявляет — std::string jointControlNamePrefix = "pose_driver_" + m->rigGeometry->GetJointNames()[ji] + ".";
3215     Объявляет — auto jointControlIndices = startsWith({ jointControlNamePrefix }, poseLogic->GuiControlNames());
3216     Если (jointControlIndices.size() == 3)
3218       Записывает в poseWithLockedValues(jointControlIndices[0]) значение jointRotations[ji * 3 + 0]
3219       Записывает в poseWithLockedValues(jointControlIndices[1]) значение jointRotations[ji * 3 + 1]
3220       Записывает в poseWithLockedValues(jointControlIndices[2]) значение jointRotations[ji * 3 + 2]
3223   Записывает в pose значение poseWithLockedValues
3226   Объявляет — const auto poseIndices = startsWith({ "pose_driver" }, poseLogic->GuiControlNames());
3227   Вызывает constantIndices.insert(constantIndices.end(), poseIndices.begin(), poseIndices.end())
3232 Объявляет — const std::vector<int>& stateLockedIndices = state.GetLockedControlIndices();
3233 Если (!stateLockedIndices.empty())
3235   Вызывает constantIndices.insert(constantIndices.end(), stateLockedIndices.begin(), stateLockedIndices.end())
3239 Если (!lockedControlIndices.empty())
3241   Вызывает constantIndices.insert(constantIndices.end(), lockedControlIndices.begin(), lockedControlIndices.end())
3244 Если (useSymmetry)
3246   Объявляет — const auto& names = poseLogic->GuiControlNames();
3247   Объявляет — const auto nonSymIndices = m->symControls->GetNonSymmetricGuiIndices();
3248   Перебор — for (int idx : nonSymIndices)
3250     Если (names[idx].starts_with("pose_driver"))
3252       Если (std::find(constantIndices.begin(), constantIndices.end(), idx) == constantIndices.end())
3253         Вызывает constantIndices.push_back(idx)
3258 Вызывает pose.MakeIndividualIndicesConstant(constantIndices)
3259 Если (useSymmetry)
3261   Объявляет — const auto symIndices = m->symControls->GuiIndicesToSymmetricIndices(constantIndices);
3262   Вызывает symPose.MakeIndividualIndicesConstant(symIndices)
3265 Объявляет — auto geometryState = m->StatePoolJacobian.Aquire();
3267 Объявляет — const int totalIters = options.body["iterations"].Value<int>();
3268 Объявляет — const auto poseDriverIndices = startsWith({ "pose_driver" }, poseLogic->GuiControlNames());
3270 Объявляет — WeightSchedule regGlobalSchedule = LoadWeightSchedule(options.body, "regGlobal");
3271 Объявляет — WeightSchedule regLocalSchedule = LoadWeightSchedule(options.body, "regLocal");
3272 Объявляет — WeightSchedule regProportionsSchedule = LoadWeightSchedule(options.body, "regProportions");
3273 Объявляет — WeightSchedule regPoseSchedule = LoadWeightSchedule(options.body, "regPose");
3275 Объявляет — WeightSchedule icpSchedule = LoadWeightSchedule(options.body, "icp");
3276 Объявляет — WeightSchedule keypointSchedule = LoadWeightSchedule(options.body, "keypoint");
3277 Объявляет — WeightSchedule landmark2DSchedule = LoadWeightSchedule(options.body, "landmark2D");
3278 Объявляет — WeightSchedule toleranceSchedule = LoadWeightSchedule(options.body, "icpTol");
3280 Объявляет — const bool logCostBreakdown = options.body["logCostBreakdown"].Value<bool>();
3282 Объявляет — float previousCost = std::numeric_limits<float>::max();
3283 Объявляет — Mesh<float> poseGeometryMesh = poseGeometry->GetMesh(0);
3287 Объявляет — int totalJoint2DConstraints = 0;
3288 Перебор — for (const auto& [mat, constraints] : viewportConstraints2D)
3289   Перебор — for (const auto& c : constraints)
3290     Если (c.isJoint)
3290       Операция — ++totalJoint2DConstraints
3291 Вызывает LOG_INFO("Body solve: proportionIndices={} joint2DConstraints={} joint2DWeight={} regProportions={}", m->localSkeletonIndices.size(), totalJoint2DConstraints, joint2DSchedule.start, regProportionsSchedule.start)
3302 Объявляет — SparseMatrix<float> poseChainMatrix;
3304 Объявляет — const auto& ctrlNames = poseLogic->GuiControlNames();
3305 Объявляет — auto findIdx = [&](const std::string& name) -> int { auto it = std::find(ctrlNames.begin(), ctrlNames.end(), name); return (it != ctrlNames.end()) ? (int)(it - ctrlNames.begin()) : -1; };
3309 Объявляет — std::vector<Eigen::Triplet<float>> trips;
3310 Объявляет — int row = 0;
3311 Объявляет — auto addPair = [&](int a, int b) { if (a < 0 || b < 0) return; trips.emplace_back(row, a, 1.0f); trips.emplace_back(row, b, -1.0f); ++row; };
3317 Перебор — for (const char* axis : { ".rx", ".ry", ".rz" })
3319   Объявляет — const int n01 = findIdx(std::string("pose_driver_neck_01") + axis);
3320   Объявляет — const int n02 = findIdx(std::string("pose_driver_neck_02") + axis);
3321   Объявляет — const int hd = findIdx(std::string("pose_driver_head") + axis);
3322   Вызывает addPair(n01, n02)
3323   Вызывает addPair(n02, hd)
3325 Если (row > 0)
3327   Вызывает poseChainMatrix.resize(row, (int)ctrlNames.size())
3328   Вызывает poseChainMatrix.setFromTriplets(trips.begin(), trips.end())
3329   Вызывает LOG_INFO("Body solve: pose-driver chain regulariser active — {} pairs", row)
3332 Объявляет — const float poseChainWeight = options.body["poseChain"].Value<float>();
3334 Объявляет — SparseMatrix<float> gwm(poseLogic->NumGUIControls(), poseLogic->NumGUIControls());
3335 Объявляет — Eigen::VectorXf prevPose = useSymmetry ? symControlsInit : state.m->GuiControls;
3336 Цикл — for (int icpIter = 0; icpIter < totalIters; ++icpIter)
3338   Объявляет — const float wRegGlobal = regGlobalSchedule.Evaluate(icpIter, totalIters);
3339   Объявляет — const float wRegLocal = regLocalSchedule.Evaluate(icpIter, totalIters);
3340   Объявляет — const float wRegProportions = regProportionsSchedule.Evaluate(icpIter, totalIters);
3341   Объявляет — const float wRegPose = regPoseSchedule.Evaluate(icpIter, totalIters);
3342   Объявляет — Eigen::VectorXf guiWeight = Eigen::VectorXf::Zero(poseLogic->NumGUIControls());
3343   Перебор — for (const auto& index : poseDriverIndices)
3343     Записывает в guiWeight[index] значение wRegPose
3344   Перебор — for (const auto& index : m->localShapeIndices)
3344     Записывает в guiWeight[index] значение wRegLocal
3345   Перебор — for (const auto& index : m->localSkeletonIndices)
3345     Записывает в guiWeight[index] значение wRegProportions
3346   Перебор — for (const auto& index : m->globalIndices)
3346     Записывает в guiWeight[index] значение wRegGlobal
3347   Вызывает LOG_INFO("Body iter {}/{}: icp={} kp={} lm2d={} joint2D={} regG={} regL={} regP={} regPose={}", icpIter + 1, totalIters, icpSchedule.Evaluate(icpIter, totalIters), keypointSchedule.Evaluate(icpIter, totalIters), landmark2DSchedule.Evaluate(icpIter, totalIters), joint2DSchedule.Evaluate(icpIter, totalIters), wRegGlobal, wRegLocal, wRegProportions, wRegPose)
3352   Вызывает gwm.setIdentity()
3353   Записывает в gwm.diagonal() значение guiWeight
3355   Если ((icpSchedule.start > 0.0f || icpSchedule.end > 0.0f) && hasIcp)
3357     Записывает в (*icpConfig)["minimumDistanceThreshold"] значение toleranceSchedule.Evaluate(icpIter, totalIters)
3358     Записывает в (*icpConfig)["normalIncompatibilityThreshold"] значение normalCompatSchedule.Evaluate(icpIter, totalIters)
3359     Перебор — for (auto& icp : icps)
3359       Вызывает icp->SetConfiguration(*icpConfig)
3361     Объявляет — const DiffData<float> guiControls = useSymmetry ? m->symControls->EvaluateSymmetricControls(symPose.Evaluate(&context)) : pose.Evaluate(&context);
3364     Объявляет — const DiffData<float> rawControls = poseLogic->EvaluateRawControls(guiControls);
3365     Объявляет — const DiffData<float> joints = poseLogic->EvaluateJoints(0, rawControls);
3366     Объявляет — const DiffData<float> rbfPsd = m->rbfLogic->EvaluatePoseControlsFromJoints(joints, true);
3367     Объявляет — const DiffData<float> rbfJoints = poseLogic->EvaluateRbfJoints(0, rbfPsd);
3368     Объявляет — const DiffData<float> twistedJoints = m->twistSwingLogic->EvaluateJointsFromJoints(joints + rbfJoints);
3370     Если (m->facePatchBlendModel && state.m->faceState)
3372       Если (!state.m->faceState)
3374         Записывает в state.m->faceState значение m->facePatchBlendModel->CreateState()
3376       Объявляет — Eigen::Matrix<float, 3, -1> faceVertices = m->facePatchBlendModel->DeformedVertices(*state.m->faceState);
3377       Объявляет — const Eigen::Matrix<float, 3, -1>& baseVertices = m->facePatchBlendModel->BaseVertices();
3378       Объявляет — Eigen::Matrix<float, 3, -1> faceOffset = faceVertices - baseVertices;
3380       Объявляет — const int totalVertices = poseGeometry->GetMesh(0).NumVertices();
3381       Объявляет — Eigen::Matrix<float, 3, -1> fullOffset = Eigen::Matrix<float, 3, -1>::Zero(3, totalVertices);
3382       Записывает в fullOffset.leftCols(m->numFaceVertices) значение faceOffset
3384       Вызывает poseGeometry->EvaluateBodyGeometryWithOffset(0, fullOffset, twistedJoints, rawControls, *geometryState)
3386     Иначе
3388       Вызывает poseGeometry->EvaluateBodyGeometry(0, twistedJoints, rawControls, *geometryState)
3392     Объявляет — Eigen::Matrix<float, 3, -1> vertices = ScaleVertices(geometryState->Vertices().Matrix(), uniformScale);
3393     Вызывает poseGeometryMesh.SetVertices(vertices)
3395     Если (poseGeometryMesh.Triangles().size()==0)
3397       Вызывает poseGeometryMesh.Triangulate()
3399     Вызывает poseGeometryMesh.CalculateVertexNormals(false, VertexNormalComputationType::VoronoiAreaWeighted, true, m->threadPool.get())
3403     Перебор — for (auto& icp : icps)
3404       Вызывает icp->SetupCorrespondences(poseGeometryMesh.Vertices(), poseGeometryMesh.VertexNormals())
3407   Объявляет — std::function<Cost<float>(Context<float>*)> costFunction = [&, icpIter](Context<float>* context) { Cost<float> cost; const DiffData<float> guiControls = useSymmetry ? m->symControls->EvaluateSymmetricControls(symPose.Evaluate(context)) : pose.Evaluate(context); const DiffData<float> rawControls = poseLogic->EvaluateRawControls(guiControls); const DiffData<float> joints = poseLogic->EvaluateJoints(0, rawControls); const DiffData<float> rbfPsd = m->rbfLogic->EvaluatePoseControlsFromJoints(joints, true); const DiffData<float> rbfJoints = poseLogic->EvaluateRbfJoints(0, rbfPsd); const DiffData<float> twistedJoints = m->twistSwingLogic->EvaluateJointsFromJoints(joints + rbfJoints); if (m->facePatchBlendModel && state.m->faceState) { Eigen::Matrix<float, 3, -1> faceVertices = m->facePatchBlendModel->DeformedVertices(*state.m->faceState); const Eigen::Matrix<float, 3, -1>& baseVertices = m->facePatchBlendModel->BaseVertices(); Eigen::Matrix<float, 3, -1> faceOffset = faceVertices - baseVertices; const int totalVertices = poseGeometry->GetMesh(0).NumVertices(); Eigen::Matrix<float, 3, -1> fullOffset = Eigen::Matrix<float, 3, -1>::Zero(3, totalVertices); fullOffset.leftCols(m->numFaceVertices) = faceOffset; poseGeometry->EvaluateBodyGeometryWithOffset(0, fullOffset, twistedJoints, rawControls, *geometryState); } else { poseGeometry->EvaluateBodyGeometry(0, twistedJoints, rawControls, *geometryState); } const DiffData<float> scaleDiff = scaleVar.Evaluate(context); DiffDataMatrix<float, 3, -1> scaledVertices = ScaleVerticesDiff(geometryState->Vertices(), scaleDiff); if ((icpSchedule.start > 0.0f || icpSchedule.end > 0.0f) && hasIcp) { const float icpWeight = icpSchedule.Evaluate(icpIter, totalIters); for (auto& icp : icps) { Cost<float> icpCost = icp->EvaluateICP(scaledVertices); cost.Add(std::move(icpCost), icpWeight, /*average=*/true); } } const float keypointWeight = keypointSchedule.Evaluate(icpIter, totalIters); AddKeypointConstraints(cost, scaledVertices, keypointCorrespondences, options.vertexMask, keypointWeight); std::vector<Eigen::Transform<float, 3, Eigen::Affine>> scaledWorldMatrices = geometryState->GetWorldMatrices(); Eigen::Matrix<float, -1, -1, Eigen::RowMajor> scaledJacobian = geometryState->GetWorldMatricesJacobian(); ScaleJointMatricesDiff(scaledWorldMatrices, scaledJacobian, scaleDiff); // Joint mask removed from BodySolveConfiguration — pass empty so all // joints carry weight 1. The underlying AddJointConstraints / // AddViewport2DConstraints treat an empty jointMask as "no mask". static const Eigen::VectorXf emptyJointMask; AddJointConstraints(cost, scaledWorldMatrices, scaledJacobian, jointCorrespondences, emptyJointMask, 0.0f); AddViewport2DConstraints(cost, scaledVertices, &scaledWorldMatrices, &scaledJacobian, viewportConstraints2D, options.vertexMask, emptyJointMask, joint2DSchedule.Evaluate(icpIter, totalIters)); const float landmark2DWeight = landmark2DSchedule.Evaluate(icpIter, totalIters); AddLandmark2DConstraints(cost, scaledVertices, poseGeometryMesh.VertexNormals(), landmarkConstraints2D, landmark2DWeight); cost.Add(gwm * guiControls, 1.0f, "gui_regularization", false); if (poseChainWeight > 0.0f && poseChainMatrix.rows() > 0) cost.Add(poseChainMatrix * guiControls, poseChainWeight, "pose_driver_chain", false); return cost; };
3481   Объявляет — GaussNewtonSolver<float>::Settings solverSettings;
3482   Записывает в solverSettings.iterations значение 1
3483   Записывает в solverSettings.reg значение 1e-4f
3484   Записывает в solverSettings.maxLineSearchIterations значение 10
3485   Записывает в solverSettings.residualErrorStoppingCriterion значение 1e-3f
3486   Записывает в solverSettings.predictionReductionStoppingCriterion значение 1e-3f
3487   Вызывает solver.Solve(costFunction, context, solverSettings)
3489   Объявляет — const Cost<float> costResult = costFunction(&context);
3490   Объявляет — const float currentCost = costResult.Value().squaredNorm();
3492   Если (logCostBreakdown)
3494     Объявляет — const DiffData<float> guiControlsLog = useSymmetry ? m->symControls->EvaluateSymmetricControls(symPose.Evaluate(&context)) : pose.Evaluate(&context);
3497     Объявляет — const DiffData<float> rawControlsLog = poseLogic->EvaluateRawControls(guiControlsLog);
3498     Объявляет — const DiffData<float> jointsLog = poseLogic->EvaluateJoints(0, rawControlsLog);
3499     Объявляет — const DiffData<float> rbfPsdLog = m->rbfLogic->EvaluatePoseControlsFromJoints(jointsLog, true);
3500     Объявляет — const DiffData<float> rbfJointsLog = poseLogic->EvaluateRbfJoints(0, rbfPsdLog);
3501     Объявляет — const DiffData<float> twistedJointsLog = m->twistSwingLogic->EvaluateJointsFromJoints(jointsLog + rbfJointsLog);
3502     Вызывает poseGeometry->EvaluateBodyGeometry(0, twistedJointsLog, rawControlsLog, *geometryState)
3503     Объявляет — const DiffData<float> scaleDiffLog = scaleVar.Evaluate(&context);
3504     Объявляет — DiffDataMatrix<float, 3, -1> scaledVerticesLog = ScaleVerticesDiff(geometryState->Vertices(), scaleDiffLog);
3506     Объявляет — float icpCostVal = 0.0f, kpCostVal = 0.0f, lm2dCostVal = 0.0f, regCostVal = 0.0f;
3507     Если ((icpSchedule.start > 0.0f || icpSchedule.end > 0.0f) && hasIcp)
3508       Перебор — for (auto& icp : icps)
3509         Обновляет icpCostVal операцией += с icp->EvaluateICP(scaledVerticesLog).Value().squaredNorm()
3511     Объявляет — Cost<float> kpCost;
3512     Вызывает AddKeypointConstraints(kpCost, scaledVerticesLog, keypointCorrespondences, options.vertexMask, 1.0f)
3513     Записывает в kpCostVal значение kpCost.Value().squaredNorm()
3516     Объявляет — Cost<float> lm2dCost;
3517     Вызывает AddLandmark2DConstraints(lm2dCost, scaledVerticesLog, poseGeometryMesh.VertexNormals(), landmarkConstraints2D, 1.0f)
3518     Записывает в lm2dCostVal значение lm2dCost.Value().squaredNorm()
3520     Записывает в regCostVal значение (gwm * guiControlsLog).Value().squaredNorm()
3521     Вызывает LOG_INFO("[body iter {}] icp={} keypoint={} landmark2D={} reg={}", icpIter + 1, icpCostVal, kpCostVal, lm2dCostVal, regCostVal)
3526   Вызывает poseGeometryMesh.SetVertices(geometryState->Vertices().Matrix())
3527   Если (poseGeometryMesh.Triangles().size() == 0)
3529     Вызывает poseGeometryMesh.Triangulate()
3531   Вызывает poseGeometryMesh.CalculateVertexNormals(false, VertexNormalComputationType::VoronoiAreaWeighted, true, m->threadPool.get())
3534   Записывает в uniformScale значение scaleVar.Value()[0]
3535   Записывает в state.m->ScaleFactor значение uniformScale
3536   Вызывает LOG_INFO("Optimized scale: {}", uniformScale)
3539   Если (!m->localSkeletonIndices.empty())
3541     Объявляет — const Eigen::VectorXf& curPose = useSymmetry ? symPose.Value() : pose.Value();
3542     Объявляет — float maxProportionDelta = 0.0f;
3543     Перебор — for (int idx : m->localSkeletonIndices)
3544       Записывает в maxProportionDelta значение std::max(maxProportionDelta, std::abs(curPose[idx] - prevPose[idx]))
3545     Вызывает LOG_INFO("  Proportion controls max delta: {}", maxProportionDelta)
3546     Записывает в prevPose значение curPose
3549   Объявляет — DiffDataMatrix<float, 3, -1> scaledVertices = ScaleVertices(geometryState->Vertices(), uniformScale);
3550   Объявляет — std::vector<Eigen::Transform<float, 3, Eigen::Affine>> scaledWorldMatrices = geometryState->GetWorldMatrices();
3551   Объявляет — Eigen::Matrix<float, -1, -1, Eigen::RowMajor> scaledJacobian = geometryState->GetWorldMatricesJacobian();
3552   Вызывает ScaleJointMatrices(scaledWorldMatrices, scaledJacobian, uniformScale)
3553   Вызывает iterationFunc(scaledVertices.Matrix(), poseGeometryMesh.VertexNormals(), icpIter, currentCost, scaledWorldMatrices)
3555   Если (icpIter >= 3)
3557     Объявляет — const float relativeCostChange = std::abs(currentCost - previousCost) / (previousCost + 1e-10f);
3558     Если (relativeCostChange < 1e-3f)
3560       Вызывает LOG_INFO("ICP converged at iteration {} (relative cost change: {})", icpIter + 1, relativeCostChange)
3561       Выходит из ближайшего цикла или switch — break;
3565   Записывает в previousCost значение currentCost
3568 Вызывает state.m->JointDeltas.setZero()
3569 Если (useSymmetry)
3571   Записывает в state.m->GuiControls значение m->symControls->SymmetricToGuiControls(symPose.Value())
3573 Иначе
3575   Записывает в state.m->GuiControls значение pose.Value()
3578 Если (!state.m->GuiControls.allFinite() || state.m->GuiControls.cwiseAbs().maxCoeff() > 1e6f)
3580   Вызывает LOG_ERROR("SolveForArbitraryMeshWithICP: solver diverged (max control={}) — reverting to prior", state.m->GuiControls.cwiseAbs().maxCoeff())
3582   Записывает в state.m->GuiControls значение state.m->GuiControlsPrior
3584 Записывает в state.m->GuiControlsPrior значение state.m->GuiControls
3585 Вызывает EvaluateState(state)
3587 Вызывает LOG_INFO("SolveForArbitraryMeshWithICP completed in {} ms", solveTimer.Current())
3592 Возвращает state.m->GuiControls
```

<a id="sym-497320"></a>

## BodyShapeEditor::SolveForArbitraryMeshWithICP::__anon849f52d81502

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 3037 · function

```
BodyShapeEditor::SolveForArbitraryMeshWithICP::__anon849f52d81502(MeshSlot s)
```

Лямбда AST · строки 3037–3039

```
3037 Захват лямбды — [&]
3038 Возвращает target.HasMesh(s) ? (int)target.MeshFor(s)->NumVertices() : 0
```

<a id="sym-497321"></a>

## BodyShapeEditor::SolveForArbitraryMeshWithICP::__anon849f52d81602

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 3135 · function

```
BodyShapeEditor::SolveForArbitraryMeshWithICP::__anon849f52d81602(const std::vector<std::string>& prefixes, const std::vector<std::string>& names)
```

Лямбда AST · строки 3135–3150

```
3134 Захват лямбды — []
3136 Объявляет — std::vector<int> result;
3137 Цикл — for (int i = 0; i < (int)names.size(); ++i)
3139   Объявляет — const auto& name = names[i];
3140   Перебор — for (const auto& prefix : prefixes)
3142     Если (name.starts_with(prefix))
3144       Вызывает result.push_back(i)
3145       Выходит из ближайшего цикла или switch — break;
3149 Возвращает result
```

<a id="sym-497322"></a>

## BodyShapeEditor::SolveForArbitraryMeshWithICP::__anon849f52d81702

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 3181 · function

```
BodyShapeEditor::SolveForArbitraryMeshWithICP::__anon849f52d81702(std::uint16_t jointIndex)
```

Лямбда AST · строки 3181–3183

```
3180 Захват лямбды — [&jointHierarchy]
3182 Возвращает jointHierarchy[jointIndex]
```

<a id="sym-497323"></a>

## BodyShapeEditor::SolveForArbitraryMeshWithICP::__anon849f52d81802

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 3305 · function

```
int BodyShapeEditor::SolveForArbitraryMeshWithICP::__anon849f52d81802(const std::string& name)
```

Лямбда AST · строки 3305–3308

```
3305 Захват лямбды — [&]
3306 Объявляет — auto it = std::find(ctrlNames.begin(), ctrlNames.end(), name);
3307 Возвращает (it != ctrlNames.end()) ? (int)(it - ctrlNames.begin()) : -1
```

<a id="sym-497324"></a>

## BodyShapeEditor::SolveForArbitraryMeshWithICP::__anon849f52d81902

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 3311 · function

```
BodyShapeEditor::SolveForArbitraryMeshWithICP::__anon849f52d81902(int a, int b)
```

Лямбда AST · строки 3311–3316

```
3311 Захват лямбды — [&]
3312 Если (a < 0 || b < 0)
3312   Завершает вызов без значения
3313 Вызывает trips.emplace_back(row, a, 1.0f)
3314 Вызывает trips.emplace_back(row, b, -1.0f)
3315 Операция — ++row
```

<a id="sym-497325"></a>

## BodyShapeEditor::SolveForArbitraryMeshWithICP::__anon849f52d81a02

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 3408 · function

```
BodyShapeEditor::SolveForArbitraryMeshWithICP::__anon849f52d81a02(Context<float>* context)
```

Лямбда AST · строки 3408–3479

```
3407 Захват лямбды — [&, icpIter]
3409 Объявляет — Cost<float> cost;
3411 Объявляет — const DiffData<float> guiControls = useSymmetry ? m->symControls->EvaluateSymmetricControls(symPose.Evaluate(context)) : pose.Evaluate(context);
3414 Объявляет — const DiffData<float> rawControls = poseLogic->EvaluateRawControls(guiControls);
3415 Объявляет — const DiffData<float> joints = poseLogic->EvaluateJoints(0, rawControls);
3416 Объявляет — const DiffData<float> rbfPsd = m->rbfLogic->EvaluatePoseControlsFromJoints(joints, true);
3417 Объявляет — const DiffData<float> rbfJoints = poseLogic->EvaluateRbfJoints(0, rbfPsd);
3418 Объявляет — const DiffData<float> twistedJoints = m->twistSwingLogic->EvaluateJointsFromJoints(joints + rbfJoints);
3420 Если (m->facePatchBlendModel && state.m->faceState)
3422   Объявляет — Eigen::Matrix<float, 3, -1> faceVertices = m->facePatchBlendModel->DeformedVertices(*state.m->faceState);
3423   Объявляет — const Eigen::Matrix<float, 3, -1>& baseVertices = m->facePatchBlendModel->BaseVertices();
3424   Объявляет — Eigen::Matrix<float, 3, -1> faceOffset = faceVertices - baseVertices;
3426   Объявляет — const int totalVertices = poseGeometry->GetMesh(0).NumVertices();
3427   Объявляет — Eigen::Matrix<float, 3, -1> fullOffset = Eigen::Matrix<float, 3, -1>::Zero(3, totalVertices);
3428   Записывает в fullOffset.leftCols(m->numFaceVertices) значение faceOffset
3430   Вызывает poseGeometry->EvaluateBodyGeometryWithOffset(0, fullOffset, twistedJoints, rawControls, *geometryState)
3432 Иначе
3434   Вызывает poseGeometry->EvaluateBodyGeometry(0, twistedJoints, rawControls, *geometryState)
3437 Объявляет — const DiffData<float> scaleDiff = scaleVar.Evaluate(context);
3438 Объявляет — DiffDataMatrix<float, 3, -1> scaledVertices = ScaleVerticesDiff(geometryState->Vertices(), scaleDiff);
3440 Если ((icpSchedule.start > 0.0f || icpSchedule.end > 0.0f) && hasIcp)
3442   Объявляет — const float icpWeight = icpSchedule.Evaluate(icpIter, totalIters);
3443   Перебор — for (auto& icp : icps)
3445     Объявляет — Cost<float> icpCost = icp->EvaluateICP(scaledVertices);
3446     Вызывает cost.Add(std::move(icpCost), icpWeight, /*average=*/true)
3450 Объявляет — const float keypointWeight = keypointSchedule.Evaluate(icpIter, totalIters);
3451 Вызывает AddKeypointConstraints(cost, scaledVertices, keypointCorrespondences, options.vertexMask, keypointWeight)
3454 Объявляет — std::vector<Eigen::Transform<float, 3, Eigen::Affine>> scaledWorldMatrices = geometryState->GetWorldMatrices();
3455 Объявляет — Eigen::Matrix<float, -1, -1, Eigen::RowMajor> scaledJacobian = geometryState->GetWorldMatricesJacobian();
3456 Вызывает ScaleJointMatricesDiff(scaledWorldMatrices, scaledJacobian, scaleDiff)
3461 Объявляет — static const Eigen::VectorXf emptyJointMask;
3462 Вызывает AddJointConstraints(cost, scaledWorldMatrices, scaledJacobian, jointCorrespondences, emptyJointMask, 0.0f)
3465 Вызывает AddViewport2DConstraints(cost, scaledVertices, &scaledWorldMatrices, &scaledJacobian, viewportConstraints2D, options.vertexMask, emptyJointMask, joint2DSchedule.Evaluate(icpIter, totalIters))
3469 Объявляет — const float landmark2DWeight = landmark2DSchedule.Evaluate(icpIter, totalIters);
3470 Вызывает AddLandmark2DConstraints(cost, scaledVertices, poseGeometryMesh.VertexNormals(), landmarkConstraints2D, landmark2DWeight)
3473 Вызывает cost.Add(gwm * guiControls, 1.0f, "gui_regularization", false)
3475 Если (poseChainWeight > 0.0f && poseChainMatrix.rows() > 0)
3476   Вызывает cost.Add(poseChainMatrix * guiControls, poseChainWeight, "pose_driver_chain", false)
3478 Возвращает cost
```

<a id="sym-497326"></a>

## BodyShapeEditor::SolveFace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 3595 · function

```
void BodyShapeEditor::SolveFace(State & state,const BodyShapeEditorTarget & target,const BodySolveConfiguration & options,IterationFunc iterationFunc)
```

AST · строки 3595–3978

```
3601 Если (!m->facePatchBlendModel)
3603   Вызывает LOG_WARNING("SolveFace: No face PatchBlendModel set")
3604   Завершает вызов без значения
3607 Если (!state.m->faceState)
3609   Записывает в state.m->faceState значение m->facePatchBlendModel->CreateState()
3612 Объявляет — auto faceOptState = m->facePatchBlendModel->CreateOptimizationState();
3613 Вызывает faceOptState.CopyFromState(*state.m->faceState)
3615 Объявляет — auto targetMeshPtr = target.MeshFor(BodyShapeEditorTarget::MeshSlot::Head);
3616 Если (!targetMeshPtr)
3618   Вызывает LOG_WARNING("SolveFace: No target mesh provided")
3619   Завершает вызов без значения
3622 Объявляет — float uniformScale = state.m->ScaleFactor;
3623 Объявляет — const Mesh<float>& targetMesh = *targetMeshPtr;
3624 Объявляет — const auto& keypointCorrespondences = target.Keypoints();
3625 Объявляет — const auto& viewportConstraints2D = target.Viewports();
3626 Объявляет — auto landmarks2DShared = target.Landmarks2D();
3627 Объявляет — auto* landmarkConstraints2D = landmarks2DShared.get();
3628 Если (landmarkConstraints2D)
3630   Объявляет — Configuration lmConfig = landmarkConstraints2D->GetConfiguration();
3631   Записывает в lmConfig["landmarksWeight"] значение options.face["landmark2D"].Value<float>()
3632   Записывает в lmConfig["innerLipWeight"] значение 0.0f
3633   Записывает в lmConfig["curveResampling"] значение options.face["curveResampling"].Value<int>()
3634   Вызывает landmarkConstraints2D->SetConfiguration(lmConfig)
3637 Объявляет — WeightSchedule faceNormalCompatSchedule = LoadWeightSchedule(options.face, "normalCompat");
3639 Объявляет — std::unique_ptr<ICPConstraints<float>> icpConstraints;
3640 Объявляет — std::unique_ptr<ICPConstraints<float>> bodyIcpConstraints;
3641 Объявляет — std::optional<Configuration> faceIcpConfig;
3642 Если ((options.face["icp"].Value<float>() > 0.0f))
3644   Записывает в icpConstraints значение std::make_unique<ICPConstraints<float>>()
3645   Вызывает icpConstraints->SetTargetMesh(targetMesh)
3646   Если (target.NonDegenerateMaskFor(BodyShapeEditorTarget::MeshSlot::Head).size() == (int)targetMesh.NumVertices())
3647     Вызывает icpConstraints->SetTargetWeights(target.NonDegenerateMaskFor(BodyShapeEditorTarget::MeshSlot::Head))
3649   Записывает в faceIcpConfig значение icpConstraints->GetConfiguration()
3650   Записывает в (*faceIcpConfig)["geometryWeight"] значение options.face["icp"].Value<float>()
3651   Записывает в (*faceIcpConfig)["point2point"] значение 0.0f
3652   Записывает в (*faceIcpConfig)["normalIncompatibilityThreshold"] значение faceNormalCompatSchedule.start
3653   Записывает в (*faceIcpConfig)["minimumDistanceThreshold"] значение options.face["icpTol"].Value<float>()
3654   Вызывает icpConstraints->SetConfiguration(*faceIcpConfig)
3659   Если (options.vertexMask.size() >= m->numFaceVertices)
3661     Объявляет — Eigen::VectorXf faceMask = options.vertexMask.head(m->numFaceVertices);
3662     Вызывает icpConstraints->SetCorrespondenceSearchVertexWeights(VertexWeights<float>(faceMask))
3663     Вызывает LOG_INFO("SolveFace: Applied head-ICP mask ({} active / {} verts)", (faceMask.array() > 0).count(), m->numFaceVertices)
3672   Если (target.HasMesh(BodyShapeEditorTarget::MeshSlot::Body))
3674     Объявляет — const auto bodyTargetPtr = target.MeshFor(BodyShapeEditorTarget::MeshSlot::Body);
3675     Объявляет — const Mesh<float>& bodyTarget = *bodyTargetPtr;
3676     Записывает в bodyIcpConstraints значение std::make_unique<ICPConstraints<float>>()
3677     Вызывает bodyIcpConstraints->SetTargetMesh(bodyTarget)
3678     Если (target.NonDegenerateMaskFor(BodyShapeEditorTarget::MeshSlot::Body).size() == (int)bodyTarget.NumVertices())
3679       Вызывает bodyIcpConstraints->SetTargetWeights(target.NonDegenerateMaskFor(BodyShapeEditorTarget::MeshSlot::Body))
3681     Объявляет — Configuration bodyIcpConfig = bodyIcpConstraints->GetConfiguration();
3682     Записывает в bodyIcpConfig["geometryWeight"] значение options.face["icp"].Value<float>()
3683     Записывает в bodyIcpConfig["point2point"] значение 0.0f
3684     Записывает в bodyIcpConfig["normalIncompatibilityThreshold"] значение faceNormalCompatSchedule.start
3685     Записывает в bodyIcpConfig["minimumDistanceThreshold"] значение options.face["icpTol"].Value<float>()
3686     Вызывает bodyIcpConstraints->SetConfiguration(bodyIcpConfig)
3688     Объявляет — const int totalRigVerts = m->rigGeometry->GetMesh(0).NumVertices();
3689     Объявляет — const int faceEnd = std::min(m->numFaceVertices, totalRigVerts);
3690     Объявляет — Eigen::VectorXf bodyRegionMask = Eigen::VectorXf::Zero(totalRigVerts);
3691     Если (options.vertexMask.size() == totalRigVerts)
3692       Записывает в bodyRegionMask.tail(totalRigVerts - faceEnd) значение options.vertexMask.tail(totalRigVerts - faceEnd)
3693     Иначе
3694       Вызывает bodyRegionMask.tail(totalRigVerts - faceEnd).setOnes()
3695     Вызывает bodyIcpConstraints->SetCorrespondenceSearchVertexWeights(VertexWeights<float>(bodyRegionMask))
3696     Вызывает LOG_INFO("SolveFace: Applied body-ICP ({} body verts active / {})", (int)(bodyRegionMask.array() > 0.0f).count(), totalRigVerts)
3701 Объявляет — auto poseGeometry = m->rigGeometry->Clone();
3702 Объявляет — auto poseLogic = m->poseLogic->Clone();
3703 Объявляет — auto geometryState = m->StatePoolJacobian.Aquire();
3705 Объявляет — const Eigen::VectorXf bodyGuiControls = state.m->GuiControls;
3716 Объявляет — BoundedVectorVariable<float> bodyPose{ bodyGuiControls };
3718 Объявляет — std::vector<int> allIndices(bodyGuiControls.size());
3719 Вызывает std::iota(allIndices.begin(), allIndices.end(), 0)
3720 Вызывает bodyPose.MakeIndividualIndicesConstant(allIndices)
3730 Объявляет — const DiffData<float> bodyRawControls = poseLogic->EvaluateRawControls(DiffData<float>(bodyGuiControls));
3731 Объявляет — const DiffData<float> bodyJoints = poseLogic->EvaluateJoints(0, bodyRawControls);
3732 Объявляет — const DiffData<float> bodyRbfPsd = m->rbfLogic->EvaluatePoseControlsFromJoints(bodyJoints, true);
3733 Объявляет — const DiffData<float> bodyRbfJoints = poseLogic->EvaluateRbfJoints(0, bodyRbfPsd);
3734 Объявляет — const DiffData<float> bodyTwistedJoints = m->twistSwingLogic->EvaluateJointsFromJoints(bodyJoints + bodyRbfJoints);
3736 Вызывает poseGeometry->EvaluateBodyGeometry(0, bodyTwistedJoints, bodyRawControls, *geometryState)
3737 Объявляет — const Eigen::Matrix<float, 3, -1> bodySkinnedVertices = geometryState->Vertices().Matrix();
3738 Объявляет — const int totalVertices = static_cast<int>(bodySkinnedVertices.cols());
3741 Объявляет — Eigen::Matrix<float, 3, -1> scaledBodyVertices = ScaleVertices(bodySkinnedVertices, uniformScale);
3743 Объявляет — Mesh<float> currentMesh;
3744 Вызывает currentMesh.SetTriangles(m->meshTriangles[0])
3745 Вызывает currentMesh.SetVertices(scaledBodyVertices)
3746 Вызывает currentMesh.Triangulate()
3747 Вызывает currentMesh.CalculateVertexNormals(false, VertexNormalComputationType::VoronoiAreaWeighted, true, m->threadPool.get())
3751 Если (bodyIcpConstraints)
3752   Вызывает bodyIcpConstraints->SetupCorrespondences(currentMesh.Vertices(), currentMesh.VertexNormals())
3755 Объявляет — int iteration = 0;
3756 Объявляет — const int faceTotalIters = options.face["iterations"].Value<int>();
3758 Объявляет — WeightSchedule faceModelRegSchedule = LoadWeightSchedule(options.face, "modelRegularization");
3759 Объявляет — WeightSchedule facePatchSmoothSchedule = LoadWeightSchedule(options.face, "patchSmoothness");
3760 Объявляет — WeightSchedule faceIcpSchedule = LoadWeightSchedule(options.face, "icp");
3761 Объявляет — WeightSchedule faceKeypointSchedule = LoadWeightSchedule(options.face, "keypoint");
3762 Объявляет — WeightSchedule faceLandmark2DSchedule = LoadWeightSchedule(options.face, "landmark2D");
3763 Объявляет — WeightSchedule faceToleranceSchedule = LoadWeightSchedule(options.face, "icpTol");
3765 Объявляет — float iterModelReg = faceModelRegSchedule.start;
3766 Объявляет — float iterPatchSmooth = facePatchSmoothSchedule.start;
3768 Объявляет — const bool faceLogCostBreakdown = options.face["logCostBreakdown"].Value<bool>();
3770 Объявляет — int faceOuterIter = 0;
3784 Объявляет — auto buildBodyOffsetWithFaceBlock = [&](const DiffDataMatrix<float, 3, -1>& faceVerts) -> DiffDataMatrix<float, 3, -1> { const Eigen::Matrix<float, 3, -1>& baseVerts = m->facePatchBlendModel->BaseVertices(); Eigen::Matrix<float, 3, -1> offsetVals = Eigen::Matrix<float, 3, -1>::Zero(3, totalVertices); offsetVals.leftCols(m->numFaceVertices) = faceVerts.Matrix().leftCols(m->numFaceVertices) - baseVerts.leftCols(m->numFaceVertices); if (!faceVerts.HasJacobian()) return DiffDataMatrix<float, 3, -1>(offsetVals); const int startCol = faceVerts.Jacobian().StartCol(); const int numCols = faceVerts.Jacobian().Cols() - startCol; auto fullJac = std::make_shared<Eigen::Matrix<float, -1, -1, Eigen::RowMajor>>( 3 * totalVertices, numCols); fullJac->setZero(); Eigen::Matrix<float, -1, -1, Eigen::RowMajor> faceJacDense(3 * m->numFaceVertices, numCols); faceVerts.Jacobian().CopyToDenseMatrix(faceJacDense); fullJac->topRows(3 * m->numFaceVertices) = faceJacDense; return DiffDataMatrix<float, 3, -1>(offsetVals, std::make_shared<DenseJacobian<float>>(fullJac, startCol)); };
3805 Объявляет — std::function<Cost<float>(Context<float>*)> faceCostFunction = [&](Context<float>* context) { Cost<float> cost; auto [faceVertices, faceCost] = m->facePatchBlendModel->EvaluateVerticesAndConstraints( context, faceOptState, iterModelReg, iterPatchSmooth); // Re-evaluate the body chain inside the lambda with the active // context so joints/raw carry a Jacobian (all-zero rows, since the // body Variable is fully locked) with column bounds registered on // `context`. EvaluateBodyGeometryWithOffset's Jacobian-aware path // needs that to size joint Jacobian buffers correctly when the // offset Jacobian is the only real gradient source. const DiffData<float> guiCtrl = bodyPose.Evaluate(context); const DiffData<float> rawCtrl = poseLogic->EvaluateRawControls(guiCtrl); const DiffData<float> jts = poseLogic->EvaluateJoints(0, rawCtrl); const DiffData<float> rbfPsd = m->rbfLogic->EvaluatePoseControlsFromJoints(jts, true); const DiffData<float> rbfJts = poseLogic->EvaluateRbfJoints(0, rbfPsd); const DiffData<float> twJts = m->twistSwingLogic->EvaluateJointsFromJoints(jts + rbfJts); // Build the bind-space offset and run the body pipeline on it. The // output lives on `geometryState->Vertices()` in body world space // with the full PBM → bind-delta → skin-deform Jacobian composed in. // DiffDataMatrix is move-only — consume `geometryState->Vertices()` // via const-ref into ScaleVertices directly, no local copy. DiffDataMatrix<float, 3, -1> offsetDiff = buildBodyOffsetWithFaceBlock(faceVertices); poseGeometry->EvaluateBodyGeometryWithOffset(0, offsetDiff, twJts, rawCtrl, *geometryState); if (context) { // Scale vertices and joint matrices for iteration callback Eigen::Matrix<float, 3, -1> scaledIterationVertices = ScaleVertices(geometryState->Vertices().Matrix(), uniformScale); std::vector<Eigen::Transform<float, 3, Eigen::Affine>> scaledWorldMatrices = geometryState->GetWorldMatrices(); ScaleJointMatrices(scaledWorldMatrices, uniformScale); Mesh<float> IterationMesh; IterationMesh.SetTriangles(m->meshTriangles[0]); IterationMesh.SetVertices(scaledIterationVertices); IterationMesh.CalculateVertexNormals(true, VertexNormalComputationType::AreaWeighted, true, m->threadPool.get()); iterationFunc(IterationMesh.Vertices(), IterationMesh.VertexNormals(), iteration++, faceCost.Value().squaredNorm(), scaledWorldMatrices); } // Scale the vertices for constraints DiffDataMatrix<float, 3, -1> scaledFinalVertices = ScaleVertices(geometryState->Vertices(), uniformScale); // ICP cost — head target on face-region rig verts, plus body target // on body-region verts when Body slot is set. if ((faceIcpSchedule.start > 0.0f || faceIcpSchedule.end > 0.0f)) { const float faceIcpWeight = faceIcpSchedule.Evaluate(faceOuterIter, faceTotalIters); if (icpConstraints) { Cost<float> icpCost = icpConstraints->EvaluateICP(scaledFinalVertices); cost.Add(std::move(icpCost), faceIcpWeight, /*average=*/true); } if (bodyIcpConstraints) { Cost<float> bodyIcpCost = bodyIcpConstraints->EvaluateICP(scaledFinalVertices); cost.Add(std::move(bodyIcpCost), faceIcpWeight, /*average=*/true); } } const float faceKeypointWeight = faceKeypointSchedule.Evaluate(faceOuterIter, faceTotalIters); AddKeypointConstraints(cost, scaledFinalVertices, keypointCorrespondences, Eigen::VectorXf(), faceKeypointWeight, m->numFaceVertices, "face_keypoints"); AddViewport2DConstraints(cost, scaledFinalVertices, nullptr, nullptr, viewportConstraints2D, Eigen::VectorXf(), Eigen::VectorXf(), 0.0f, m->numFaceVertices); const float faceLandmark2DWeight = faceLandmark2DSchedule.Evaluate(faceOuterIter, faceTotalIters); AddLandmark2DConstraints(cost, scaledFinalVertices, currentMesh.VertexNormals(), landmarkConstraints2D, faceLandmark2DWeight); cost.Add(std::move(faceCost), 1.0f, true); return cost; };
3884 Вызывает faceOptState.SetOptimizeScale(true)
3886 Объявляет — GaussNewtonSolver<float> faceSolver;
3887 Объявляет — Context<float> faceContext;
3889 Объявляет — GaussNewtonSolver<float>::Settings faceSettings;
3890 Записывает в faceSettings.iterations значение 1
3891 Записывает в faceSettings.reg значение options.face["lmDamping"].Value<float>()
3894 Объявляет — std::vector<Eigen::Vector3i> faceOnlyTris;
3895 Цикл — for (int t = 0; t < static_cast<int>(m->meshTriangles[0].cols()); ++t)
3897   Объявляет — const auto& tri = m->meshTriangles[0].col(t);
3898   Если (tri[0] < m->numFaceVertices && tri[1] < m->numFaceVertices && tri[2] < m->numFaceVertices)
3899     Вызывает faceOnlyTris.push_back(tri)
3901 Объявляет — Eigen::Matrix<int, 3, -1> faceTriMatrix(3, faceOnlyTris.size());
3902 Цикл — for (size_t i = 0; i < faceOnlyTris.size(); ++i)
3903   Записывает в faceTriMatrix.col(i) значение faceOnlyTris[i]
3904 Объявляет — Mesh<float> faceMesh;
3905 Вызывает faceMesh.SetTriangles(std::move(faceTriMatrix))
3907 Объявляет — Timer faceTimer;
3908 Цикл — for (faceOuterIter = 0; faceOuterIter < faceTotalIters; ++faceOuterIter)
3910   Записывает в iterModelReg значение faceModelRegSchedule.Evaluate(faceOuterIter, faceTotalIters)
3911   Записывает в iterPatchSmooth значение facePatchSmoothSchedule.Evaluate(faceOuterIter, faceTotalIters)
3912   Вызывает LOG_INFO("Face iter {}/{}: icp={} kp={} lm2d={} modelReg={} patchSmooth={} lmDamp={}", faceOuterIter + 1, faceTotalIters, faceIcpSchedule.Evaluate(faceOuterIter, faceTotalIters), faceKeypointSchedule.Evaluate(faceOuterIter, faceTotalIters), faceLandmark2DSchedule.Evaluate(faceOuterIter, faceTotalIters), iterModelReg, iterPatchSmooth, options.face["lmDamping"].Value<float>())
3923   Объявляет — auto [currentFaceVerts, _] = m->facePatchBlendModel->EvaluateVerticesAndConstraints( nullptr, faceOptState, iterModelReg, iterPatchSmooth);
3925   Объявляет — DiffDataMatrix<float, 3, -1> snapshotOffset = buildBodyOffsetWithFaceBlock(currentFaceVerts);
3926   Вызывает poseGeometry->EvaluateBodyGeometryWithOffset(0, snapshotOffset, bodyTwistedJoints, bodyRawControls, *geometryState)
3927   Объявляет — Eigen::Matrix<float, 3, -1> faceVerts = geometryState->Vertices().Matrix().leftCols(m->numFaceVertices);
3928   Обновляет faceVerts операцией *= с uniformScale
3930   Вызывает faceMesh.SetVertices(faceVerts)
3931   Вызывает faceMesh.CalculateVertexNormals(false, VertexNormalComputationType::AreaWeighted, true, m->threadPool.get())
3933   Если (icpConstraints && faceIcpConfig)
3935     Записывает в (*faceIcpConfig)["minimumDistanceThreshold"] значение faceToleranceSchedule.Evaluate(faceOuterIter, faceTotalIters)
3936     Записывает в (*faceIcpConfig)["normalIncompatibilityThreshold"] значение faceNormalCompatSchedule.Evaluate(faceOuterIter, faceTotalIters)
3937     Вызывает icpConstraints->SetConfiguration(*faceIcpConfig)
3938     Вызывает icpConstraints->SetupCorrespondences(faceMesh.Vertices(), faceMesh.VertexNormals())
3941   Вызывает faceSolver.Solve(faceCostFunction, faceContext, faceSettings)
3943   Если (faceLogCostBreakdown)
3945     Объявляет — auto [faceVertsLog, _faceRegCost] = m->facePatchBlendModel->EvaluateVerticesAndConstraints( nullptr, faceOptState, iterModelReg, iterPatchSmooth);
3947     Объявляет — DiffDataMatrix<float, 3, -1> logOffset = buildBodyOffsetWithFaceBlock(faceVertsLog);
3948     Вызывает poseGeometry->EvaluateBodyGeometryWithOffset(0, logOffset, bodyTwistedJoints, bodyRawControls, *geometryState)
3949     Объявляет — DiffDataMatrix<float, 3, -1> scaledVertsLog = ScaleVertices(geometryState->Vertices(), uniformScale);
3951     Объявляет — float faceIcpCostVal = 0.0f, faceKpCostVal = 0.0f, faceLm2dCostVal = 0.0f;
3952     Если ((faceIcpSchedule.start > 0.0f || faceIcpSchedule.end > 0.0f) && icpConstraints)
3953       Записывает в faceIcpCostVal значение icpConstraints->EvaluateICP(scaledVertsLog).Value().squaredNorm()
3955     Объявляет — Cost<float> kpCost;
3956     Вызывает AddKeypointConstraints(kpCost, scaledVertsLog, keypointCorrespondences, Eigen::VectorXf(), 1.0f, m->numFaceVertices, "face_keypoints")
3957     Записывает в faceKpCostVal значение kpCost.Value().squaredNorm()
3960     Объявляет — Cost<float> lm2dCost;
3961     Вызывает AddLandmark2DConstraints(lm2dCost, scaledVertsLog, currentMesh.VertexNormals(), landmarkConstraints2D, 1.0f)
3962     Записывает в faceLm2dCostVal значение lm2dCost.Value().squaredNorm()
3964     Вызывает LOG_INFO("[face iter {}] icp={} keypoint={} landmark2D={}", faceOuterIter + 1, faceIcpCostVal, faceKpCostVal, faceLm2dCostVal)
3969   Вызывает faceOptState.BakeRotationLinearization()
3971 Вызывает LOG_INFO("SolveFace completed in {} ms ({} iters)", faceTimer.Current(), options.face["iterations"].Value<int>())
3973 Вызывает faceOptState.CopyToState(*state.m->faceState)
3974 Вызывает EvaluateState(state)
```

<a id="sym-497327"></a>

## BodyShapeEditor::SolveFace::__anon849f52d81b02

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 3806 · function

```
BodyShapeEditor::SolveFace::__anon849f52d81b02(Context<float>* context)
```

Лямбда AST · строки 3806–3882

```
3805 Захват лямбды — [&]
3807 Объявляет — Cost<float> cost;
3809 Объявляет — auto [faceVertices, faceCost] = m->facePatchBlendModel->EvaluateVerticesAndConstraints( context, faceOptState, iterModelReg, iterPatchSmooth);
3818 Объявляет — const DiffData<float> guiCtrl = bodyPose.Evaluate(context);
3819 Объявляет — const DiffData<float> rawCtrl = poseLogic->EvaluateRawControls(guiCtrl);
3820 Объявляет — const DiffData<float> jts = poseLogic->EvaluateJoints(0, rawCtrl);
3821 Объявляет — const DiffData<float> rbfPsd = m->rbfLogic->EvaluatePoseControlsFromJoints(jts, true);
3822 Объявляет — const DiffData<float> rbfJts = poseLogic->EvaluateRbfJoints(0, rbfPsd);
3823 Объявляет — const DiffData<float> twJts = m->twistSwingLogic->EvaluateJointsFromJoints(jts + rbfJts);
3830 Объявляет — DiffDataMatrix<float, 3, -1> offsetDiff = buildBodyOffsetWithFaceBlock(faceVertices);
3831 Вызывает poseGeometry->EvaluateBodyGeometryWithOffset(0, offsetDiff, twJts, rawCtrl, *geometryState)
3833 Если (context)
3836   Объявляет — Eigen::Matrix<float, 3, -1> scaledIterationVertices = ScaleVertices(geometryState->Vertices().Matrix(), uniformScale);
3837   Объявляет — std::vector<Eigen::Transform<float, 3, Eigen::Affine>> scaledWorldMatrices = geometryState->GetWorldMatrices();
3838   Вызывает ScaleJointMatrices(scaledWorldMatrices, uniformScale)
3840   Объявляет — Mesh<float> IterationMesh;
3841   Вызывает IterationMesh.SetTriangles(m->meshTriangles[0])
3842   Вызывает IterationMesh.SetVertices(scaledIterationVertices)
3843   Вызывает IterationMesh.CalculateVertexNormals(true, VertexNormalComputationType::AreaWeighted, true, m->threadPool.get())
3844   Вызывает iterationFunc(IterationMesh.Vertices(), IterationMesh.VertexNormals(), iteration++, faceCost.Value().squaredNorm(), scaledWorldMatrices)
3848 Объявляет — DiffDataMatrix<float, 3, -1> scaledFinalVertices = ScaleVertices(geometryState->Vertices(), uniformScale);
3852 Если ((faceIcpSchedule.start > 0.0f || faceIcpSchedule.end > 0.0f))
3854   Объявляет — const float faceIcpWeight = faceIcpSchedule.Evaluate(faceOuterIter, faceTotalIters);
3855   Если (icpConstraints)
3857     Объявляет — Cost<float> icpCost = icpConstraints->EvaluateICP(scaledFinalVertices);
3858     Вызывает cost.Add(std::move(icpCost), faceIcpWeight, /*average=*/true)
3860   Если (bodyIcpConstraints)
3862     Объявляет — Cost<float> bodyIcpCost = bodyIcpConstraints->EvaluateICP(scaledFinalVertices);
3863     Вызывает cost.Add(std::move(bodyIcpCost), faceIcpWeight, /*average=*/true)
3867 Объявляет — const float faceKeypointWeight = faceKeypointSchedule.Evaluate(faceOuterIter, faceTotalIters);
3868 Вызывает AddKeypointConstraints(cost, scaledFinalVertices, keypointCorrespondences, Eigen::VectorXf(), faceKeypointWeight, m->numFaceVertices, "face_keypoints")
3871 Вызывает AddViewport2DConstraints(cost, scaledFinalVertices, nullptr, nullptr, viewportConstraints2D, Eigen::VectorXf(), Eigen::VectorXf(), 0.0f, m->numFaceVertices)
3875 Объявляет — const float faceLandmark2DWeight = faceLandmark2DSchedule.Evaluate(faceOuterIter, faceTotalIters);
3876 Вызывает AddLandmark2DConstraints(cost, scaledFinalVertices, currentMesh.VertexNormals(), landmarkConstraints2D, faceLandmark2DWeight)
3880 Вызывает cost.Add(std::move(faceCost), 1.0f, true)
3881 Возвращает cost
```

<a id="sym-497328"></a>

## BodyShapeEditor::RunPipeline

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 3979 · function

```
void BodyShapeEditor::RunPipeline(State & state,const BodyShapeEditorTarget & target,const BodySolveConfiguration & defaultConfig,const std::vector<SolveStep> & steps,IterationFunc iterationFunc,std::function<void (int,int,const std::string &)> progressFunc)
```

AST · строки 3979–4156

```
3987 Объявляет — const int totalSteps = static_cast<int>(steps.size());
4002 Объявляет — auto buildStepTarget = [&](const SolveStep& s) -> BodyShapeEditorTarget { using MeshSlot = BodyShapeEditorTarget::MeshSlot; BodyShapeEditorTarget t = target; if (!target.HasAnyMesh()) return t; BodyShapeEditorTarget newT; if (s.targetSlot == MeshSlot::Combined) { if (target.HasMesh(MeshSlot::Combined)) { newT.SetMesh(MeshSlot::Combined, target.MeshFor(MeshSlot::Combined)); } else if (target.HasMesh(MeshSlot::Head) && target.HasMesh(MeshSlot::Body)) { newT.SetMesh(MeshSlot::Head, target.MeshFor(MeshSlot::Head)); newT.SetMesh(MeshSlot::Body, target.MeshFor(MeshSlot::Body)); } else if (target.HasMesh(MeshSlot::Head)) newT.SetMesh(MeshSlot::Head, target.MeshFor(MeshSlot::Head)); else if (target.HasMesh(MeshSlot::Body)) newT.SetMesh(MeshSlot::Body, target.MeshFor(MeshSlot::Body)); } else // explicit Head or Body: only that slot { if (target.HasMesh(s.targetSlot)) newT.SetMesh(s.targetSlot, target.MeshFor(s.targetSlot)); } if (!newT.HasAnyMesh()) return t; // fallback keeps the step runnable even with an orphan slot for (const auto& [v, p] : target.Keypoints()) newT.AddKeypoint(v, p); for (const auto& [v, p] : target.Joints()) newT.AddJointCorrespondence(v, p); newT.SetLandmarks2D(target.Landmarks2D()); for (const auto& vp : target.Viewports()) newT.AddViewportConstraints(vp.first, vp.second); return newT; };
4041 Цикл — for (int stepIdx = 0; stepIdx < totalSteps; ++stepIdx)
4043   Объявляет — const auto& step = steps[stepIdx];
4044   Если (!step.enabled)
4044     Переходит к следующей итерации — continue;
4049   Объявляет — BodySolveConfiguration stepConfig = defaultConfig;
4050   Выбор ветви — switch (step.kind)
4052     Ветка StepKind::BodySolve
4052       Записывает в stepConfig.body значение step.config
4052       Выходит из ближайшего цикла или switch — break;
4053     Ветка StepKind::FaceSolve
4053       Записывает в stepConfig.face значение step.config
4053       Выходит из ближайшего цикла или switch — break;
4054     Ветка StepKind::Refine
4054       Записывает в stepConfig.refinement значение step.config
4054       Выходит из ближайшего цикла или switch — break;
4055     Ветка default
4055       Выходит из ближайшего цикла или switch — break;
4057   Записывает в stepConfig.vertexMask значение step.vertexMask.size() > 0 ? step.vertexMask : defaultConfig.vertexMask
4058   Записывает в stepConfig.lockScale значение step.lockScale
4060   Объявляет — const auto& lockedControls = step.lockedControls;
4061   Если (!lockedControls.empty())
4062     Вызывает state.SetLockedControlIndices(lockedControls)
4063   Иначе
4064     Вызывает state.ClearLockedControls()
4066   Если (!step.initialControls.empty())
4068     Объявляет — Eigen::VectorXf controls = state.GetGuiControls();
4069     Объявляет — const auto& names = m->poseLogic->GuiControlNames();
4070     Перебор — for (const auto& [name, value] : step.initialControls)
4072       Объявляет — auto it = std::find(names.begin(), names.end(), name);
4073       Если (it != names.end())
4074         Записывает в controls[static_cast<int>(std::distance(names.begin(), it))] значение value
4075       Иначе
4076         Вызывает LOG_WARNING("Pipeline step {}: unknown control '{}'", stepIdx + 1, name)
4078     Вызывает state.SetGuiControls(controls)
4081   Объявляет — BodyShapeEditorTarget stepTarget = buildStepTarget(step);
4087   Объявляет — auto nv = [&](BodyShapeEditorTarget::MeshSlot s) { return stepTarget.HasMesh(s) ? (int)stepTarget.MeshFor(s)->NumVertices() : 0; };
4090   Вызывает LOG_INFO("Pipeline step {}/{} '{}' kind={} requestedSlot={} -> stepTarget slots=[head={}v body={}v combined={}v] lockScale={} maskedVerts={}", stepIdx + 1, totalSteps, step.name, (int)step.kind, (int)step.targetSlot, nv(BodyShapeEditorTarget::MeshSlot::Head), nv(BodyShapeEditorTarget::MeshSlot::Body), nv(BodyShapeEditorTarget::MeshSlot::Combined), step.lockScale, stepConfig.vertexMask.size() > 0 ? (int)(stepConfig.vertexMask.array() > 0.0f).count() : 0)
4101   Выбор ветви — switch (step.kind)
4103     Ветка StepKind::Align
4104       Вызывает progressFunc(stepIdx + 1, totalSteps, "Align")
4105       Вызывает AlignToTargetMesh(state, stepTarget)
4106       Выходит из ближайшего цикла или switch — break;
4107     Ветка StepKind::BodySolve
4108       Вызывает progressFunc(stepIdx + 1, totalSteps, "Body Solve")
4109       Вызывает SolveForArbitraryMeshWithICP(state, stepTarget, stepConfig, lockedControls, iterationFunc)
4110       Выходит из ближайшего цикла или switch — break;
4111     Ветка StepKind::FaceSolve
4112       Вызывает progressFunc(stepIdx + 1, totalSteps, "Face Solve")
4113       Вызывает SolveFace(state, stepTarget, stepConfig, iterationFunc)
4114       Выходит из ближайшего цикла или switch — break;
4115     Ветка StepKind::AdaptNeck
4116       Вызывает progressFunc(stepIdx + 1, totalSteps, "Adapt Neck Seam")
4117       Вызывает AdaptNeckSeam(state, step.seamLaplacian, step.seamRings, step.seamIterations, step.seamLockSide)
4118       Выходит из ближайшего цикла или switch — break;
4119     Ветка StepKind::Refine
4120       Вызывает progressFunc(stepIdx + 1, totalSteps, "Refine Vertices")
4121       Вызывает RefineVertices(state, stepTarget, stepConfig)
4122       Выходит из ближайшего цикла или switch — break;
4125   Вызывает LOG_INFO("Pipeline step {} completed", stepIdx + 1)
4130   Объявляет — const auto& names = m->poseLogic->GuiControlNames();
4131   Объявляет — auto readC = [&](const char* n) -> float { auto it = std::find(names.begin(), names.end(), std::string(n)); return it == names.end() ? std::numeric_limits<float>::quiet_NaN() : state.GetGuiControls()[int(it - names.begin())]; };
4136   Вызывает LOG_INFO("PostStep{}: root=({},{},{}) pelvis=({},{},{})", stepIdx + 1, readC("pose_rigid_root.tx"), readC("pose_rigid_root.ty"), readC("pose_rigid_root.tz"), readC("pose_rigid_pelvis.rx"), readC("pose_rigid_pelvis.ry"), readC("pose_rigid_pelvis.rz"))
4142 Вызывает EvaluateState(state)
4146 Объявляет — const auto& names = m->poseLogic->GuiControlNames();
4147 Объявляет — auto readC = [&](const char* n) -> float { auto it = std::find(names.begin(), names.end(), std::string(n)); return it == names.end() ? std::numeric_limits<float>::quiet_NaN() : state.GetGuiControls()[int(it - names.begin())]; };
4152 Вызывает LOG_INFO("RunPipeline: FINAL root=({},{},{}) pelvis=({},{},{})", readC("pose_rigid_root.tx"), readC("pose_rigid_root.ty"), readC("pose_rigid_root.tz"), readC("pose_rigid_pelvis.rx"), readC("pose_rigid_pelvis.ry"), readC("pose_rigid_pelvis.rz"))
```

<a id="sym-497329"></a>

## BodyShapeEditor::RunPipeline::__anon849f52d81c02

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4003 · function

```
BodyShapeEditorTarget BodyShapeEditor::RunPipeline::__anon849f52d81c02(const SolveStep& s)
```

Лямбда AST · строки 4003–4039

```
4002 Захват лямбды — [&]
4004 Операция — using MeshSlot = BodyShapeEditorTarget::MeshSlot;
4005 Объявляет — BodyShapeEditorTarget t = target;
4006 Если (!target.HasAnyMesh())
4006   Возвращает t
4008 Объявляет — BodyShapeEditorTarget newT;
4009 Если (s.targetSlot == MeshSlot::Combined)
4011   Если (target.HasMesh(MeshSlot::Combined))
4013     Вызывает newT.SetMesh(MeshSlot::Combined, target.MeshFor(MeshSlot::Combined))
4015   Иначе
4015     Если (target.HasMesh(MeshSlot::Head) && target.HasMesh(MeshSlot::Body))
4017       Вызывает newT.SetMesh(MeshSlot::Head, target.MeshFor(MeshSlot::Head))
4018       Вызывает newT.SetMesh(MeshSlot::Body, target.MeshFor(MeshSlot::Body))
4020     Иначе
4020       Если (target.HasMesh(MeshSlot::Head))
4021         Вызывает newT.SetMesh(MeshSlot::Head, target.MeshFor(MeshSlot::Head))
4022       Иначе
4022         Если (target.HasMesh(MeshSlot::Body))
4023           Вызывает newT.SetMesh(MeshSlot::Body, target.MeshFor(MeshSlot::Body))
4025 Иначе
4027   Если (target.HasMesh(s.targetSlot))
4028     Вызывает newT.SetMesh(s.targetSlot, target.MeshFor(s.targetSlot))
4031 Если (!newT.HasAnyMesh())
4032   Возвращает t
4034 Перебор — for (const auto& [v, p] : target.Keypoints())
4034   Вызывает newT.AddKeypoint(v, p)
4035 Перебор — for (const auto& [v, p] : target.Joints())
4035   Вызывает newT.AddJointCorrespondence(v, p)
4036 Вызывает newT.SetLandmarks2D(target.Landmarks2D())
4037 Перебор — for (const auto& vp : target.Viewports())
4037   Вызывает newT.AddViewportConstraints(vp.first, vp.second)
4038 Возвращает newT
```

<a id="sym-497330"></a>

## BodyShapeEditor::RunPipeline::__anon849f52d81d02

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4087 · function

```
BodyShapeEditor::RunPipeline::__anon849f52d81d02(BodyShapeEditorTarget::MeshSlot s)
```

Лямбда AST · строки 4087–4089

```
4087 Захват лямбды — [&]
4088 Возвращает stepTarget.HasMesh(s) ? (int)stepTarget.MeshFor(s)->NumVertices() : 0
```

<a id="sym-497331"></a>

## BodyShapeEditor::RunPipeline::__anon849f52d81e02

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4131 · function

```
float BodyShapeEditor::RunPipeline::__anon849f52d81e02(const char* n)
```

Лямбда AST · строки 4131–4135

```
4131 Захват лямбды — [&]
4132 Объявляет — auto it = std::find(names.begin(), names.end(), std::string(n));
4133 Возвращает it == names.end() ? std::numeric_limits<float>::quiet_NaN() : state.GetGuiControls()[int(it - names.begin())]
```

<a id="sym-497332"></a>

## BodyShapeEditor::RunPipeline::__anon849f52d81f02

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4147 · function

```
float BodyShapeEditor::RunPipeline::__anon849f52d81f02(const char* n)
```

Лямбда AST · строки 4147–4151

```
4147 Захват лямбды — [&]
4148 Объявляет — auto it = std::find(names.begin(), names.end(), std::string(n));
4149 Возвращает it == names.end() ? std::numeric_limits<float>::quiet_NaN() : state.GetGuiControls()[int(it - names.begin())]
```

<a id="sym-497333"></a>

## BodyShapeEditor::RefineVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4158 · function

```
void BodyShapeEditor::RefineVertices(State & state,const BodyShapeEditorTarget & target,const BodySolveConfiguration & solveConfig)
```

AST · строки 4158–4411

```
4163 Объявляет — const auto& refinementSettings = solveConfig.refinement;
4164 Объявляет — auto targetMeshPtr = target.PrimaryMesh();
4165 Если (!targetMeshPtr)
4167   Вызывает LOG_WARNING("RefineVertices: No target mesh provided")
4168   Завершает вызов без значения
4170 Объявляет — float uniformScale = state.m->ScaleFactor;
4171 Объявляет — const Mesh<float>& targetMesh = *targetMeshPtr;
4173 Объявляет — auto geometryState = m->StatePoolJacobian.Aquire();
4174 Объявляет — const DiffData<float> rawControls = m->poseLogic->EvaluateRawControls(state.m->GuiControls);
4175 Объявляет — const DiffData<float> joints = m->poseLogic->EvaluateJoints(0, rawControls);
4176 Объявляет — const DiffData<float> rbfPsd = m->rbfLogic->EvaluatePoseControlsFromJoints(joints, true);
4177 Объявляет — const DiffData<float> rbfJoints = m->poseLogic->EvaluateRbfJoints(0, rbfPsd);
4178 Объявляет — const DiffData<float> twistedJoints = m->twistSwingLogic->EvaluateJointsFromJoints(joints + rbfJoints);
4180 Объявляет — const int totalVertices = m->rigGeometry->GetMesh(0).NumVertices();
4181 Объявляет — Eigen::Matrix<float, 3, -1> fullOffset = Eigen::Matrix<float, 3, -1>::Zero(3, totalVertices);
4194 Объявляет — const bool haveVD = (state.m->VertexDeltas.cols() == totalVertices);
4195 Если (haveVD)
4196   Обновляет fullOffset операцией += с state.m->VertexDeltas
4198 Если (m->facePatchBlendModel && state.m->faceState)
4200   Объявляет — const Eigen::Matrix<float, 3, -1> faceOffset = m->facePatchBlendModel->DeformedVertices(*state.m->faceState) - m->facePatchBlendModel->BaseVertices();
4201   Обновляет fullOffset.leftCols(m->numFaceVertices) операцией += с faceOffset
4204 Если (state.m->BodySeamDelta.cols() == totalVertices)
4205   Обновляет fullOffset операцией += с state.m->BodySeamDelta
4207 Вызывает m->rigGeometry->EvaluateBodyGeometryWithOffset(0, fullOffset, twistedJoints, rawControls, *geometryState)
4209 Объявляет — Eigen::Matrix<float, 3, -1> scaledVertices = ScaleVertices(geometryState->Vertices().Matrix(), uniformScale);
4211 Объявляет — Mesh<float> poseGeometryMesh = m->rigGeometry->GetMesh(0);
4212 Вызывает poseGeometryMesh.Triangulate()
4213 Вызывает poseGeometryMesh.SetVertices(scaledVertices)
4214 Вызывает poseGeometryMesh.CalculateVertexNormals(false, VertexNormalComputationType::VoronoiAreaWeighted, true, m->threadPool.get())
4216 Объявляет — const int numVertices = int(geometryState->Vertices().Cols());
4224 Операция — using MeshSlot = BodyShapeEditorTarget::MeshSlot;
4225 Объявляет — Eigen::Matrix<float, 3, -1> initialTargetPositions = scaledVertices;
4227 Объявляет — const float icpTol = refinementSettings["icpTol"].Value<float>();
4229 Объявляет — const bool dualHeadBody = !target.HasMesh(MeshSlot::Combined) && target.HasMesh(MeshSlot::Head) && target.HasMesh(MeshSlot::Body);
4233 Объявляет — MeshCorrespondenceSearch<float> headSearch, bodySearch, singleSearch;
4234 Объявляет — const Mesh<float>* headMeshPtr = nullptr;
4235 Объявляет — const Mesh<float>* bodyMeshPtr = nullptr;
4236 Объявляет — const Mesh<float>* singleMeshPtr = nullptr;
4238 Если (dualHeadBody)
4240   Записывает в headMeshPtr значение target.MeshFor(MeshSlot::Head).get()
4241   Записывает в bodyMeshPtr значение target.MeshFor(MeshSlot::Body).get()
4242   Вызывает headSearch.Init(*headMeshPtr)
4243   Вызывает bodySearch.Init(*bodyMeshPtr)
4244   Вызывает LOG_INFO("RefineVertices: dual-head+body search (headVerts={} bodyVerts={} faceCut={})", (int)headMeshPtr->NumVertices(), (int)bodyMeshPtr->NumVertices(), m->numFaceVertices)
4247 Иначе
4249   Записывает в singleMeshPtr значение &targetMesh
4250   Вызывает singleSearch.Init(*singleMeshPtr)
4251   Вызывает LOG_INFO("RefineVertices: single search (targetVerts={})", (int)singleMeshPtr->NumVertices())
4256 Объявляет — const Eigen::VectorXf& headTargetMask = dualHeadBody ? target.NonDegenerateMaskFor(MeshSlot::Head) : Eigen::VectorXf();
4257 Объявляет — const Eigen::VectorXf& bodyTargetMask = dualHeadBody ? target.NonDegenerateMaskFor(MeshSlot::Body) : Eigen::VectorXf();
4258 Объявляет — Eigen::VectorXf singleTargetMask;
4259 Если (!dualHeadBody)
4262   Цикл — for (int s = 0; s < (int)MeshSlot::Combined + 1; ++s)
4264     Объявляет — const auto slot = static_cast<MeshSlot>(s);
4265     Если (target.MeshFor(slot).get() == singleMeshPtr)
4265       Записывает в singleTargetMask значение target.NonDegenerateMaskFor(slot)
4265       Выходит из ближайшего цикла или switch — break;
4269 Объявляет — int rejected = 0;
4270 Объявляет — int rejectedDegen = 0;
4271 Цикл — for (int i = 0; i < numVertices; ++i)
4273   Объявляет — const bool useHead = dualHeadBody && i < m->numFaceVertices;
4274   Объявляет — auto& search = dualHeadBody ? (useHead ? headSearch : bodySearch) : singleSearch;
4275   Объявляет — const Mesh<float>& meshForLookup = dualHeadBody ? (useHead ? *headMeshPtr : *bodyMeshPtr) : *singleMeshPtr;
4278   Объявляет — const Eigen::VectorXf& tgtMask = dualHeadBody ? (useHead ? headTargetMask : bodyTargetMask) : singleTargetMask;
4281   Объявляет — const BarycentricCoordinates<float, 3> bc = search.Search(scaledVertices.col(i));
4286   Если (tgtMask.size() == (int)meshForLookup.NumVertices())
4288     Объявляет — const auto& idx = bc.Indices();
4289     Объявляет — const float w = tgtMask(idx[0]) + tgtMask(idx[1]) + tgtMask(idx[2]);
4290     Если (w <= 0.0f)
4292       Записывает в initialTargetPositions.col(i) значение scaledVertices.col(i)
4293       Операция — ++rejectedDegen
4294       Переходит к следующей итерации — continue;
4298   Записывает в initialTargetPositions.col(i) значение bc.Evaluate<3>(meshForLookup.Vertices())
4299   Если (icpTol > 0.0f)
4301     Объявляет — const float dist = (initialTargetPositions.col(i) - scaledVertices.col(i)).norm();
4302     Если (dist > icpTol)
4304       Записывает в initialTargetPositions.col(i) значение scaledVertices.col(i)
4305       Операция — ++rejected
4309 Если (rejectedDegen > 0)
4310   Вызывает LOG_INFO("RefineVertices: rejected {} correspondences on degenerate target tris", rejectedDegen)
4311 Если (icpTol > 0.0f)
4312   Вызывает LOG_INFO("RefineVertices: icpTol={} rejected {} / {} correspondences", icpTol, rejected, numVertices)
4315 Объявляет — DeformationModelVertex<float> vertexDefModel;
4316 Вызывает vertexDefModel.SetMeshTopology(poseGeometryMesh)
4317 Вызывает vertexDefModel.SetRestVertices(geometryState->Vertices().Matrix())
4319 Объявляет — Configuration vertexConfig = vertexDefModel.GetConfiguration();
4320 Вызывает vertexConfig["vertexOffsetRegularization"].Set(0.0f)
4321 Вызывает vertexConfig["vertexLaplacian"].Set(refinementSettings["laplacian"].Value<float>())
4322 Вызывает vertexConfig["dihedralBending"].Set(refinementSettings["bending"].Value<float>())
4323 Вызывает vertexConfig["projectiveStrain"].Set(refinementSettings["strain"].Value<float>())
4324 Вызывает vertexDefModel.SetConfiguration(vertexConfig)
4326 Вызывает vertexDefModel.SetVertexOffsets(Eigen::Matrix<float, 3, -1>::Zero(3, numVertices))
4327 Объявляет — Context<float> vertexContext;
4328 Объявляет — GaussNewtonSolver<float> vertexSolver;
4330 Объявляет — Vector<float> fitWeights = Vector<float>::Ones(numVertices);
4331 Если (solveConfig.vertexMask.size() == numVertices)
4333   Записывает в fitWeights значение solveConfig.vertexMask
4335 Иначе
4335   Если (solveConfig.vertexMask.size() > 0)
4337     Вызывает LOG_WARNING("RefineVertices: vertexMask size ({}) doesn't match vertex count ({}), ignoring mask", solveConfig.vertexMask.size(), numVertices)
4341 Объявляет — const auto& keypointCorrespondences = target.Keypoints();
4342 Объявляет — const auto& viewportConstraints2D = target.Viewports();
4343 Объявляет — auto landmarks2DShared = target.Landmarks2D();
4344 Объявляет — auto* landmarkConstraints2D = landmarks2DShared.get();
4345 Вызывает UpdateLandmarkConstraintsConfig(landmarkConstraints2D, solveConfig)
4350 Объявляет — std::function<Cost<float>(Context<float>*)> vertexCostFunction = [&](Context<float>* ctx) { Cost<float> cost; DiffDataMatrix<float, 3, -1> deformedVertices = vertexDefModel.EvaluateVertices(ctx); DiffDataMatrix<float, 3, -1> scaledDeformedVertices = ScaleVertices(deformedVertices, uniformScale); Eigen::VectorXi allIndices(numVertices); for (int i = 0; i < numVertices; ++i) allIndices[i] = i; cost.Add(PointPointConstraintFunction<float, 3>::Evaluate( scaledDeformedVertices, allIndices, initialTargetPositions, fitWeights, refinementSettings["vertexWeight"].Value<float>()), 1.0f, "vertex_correspondence"); AddKeypointConstraints(cost, scaledDeformedVertices, keypointCorrespondences, solveConfig.vertexMask, refinementSettings["keypoint"].Value<float>()); AddViewport2DConstraints(cost, scaledDeformedVertices, nullptr, nullptr, viewportConstraints2D, solveConfig.vertexMask, Eigen::VectorXf(), 0.0f); AddLandmark2DConstraints(cost, scaledDeformedVertices, poseGeometryMesh.VertexNormals(), landmarkConstraints2D, refinementSettings["landmark2D"].Value<float>()); cost.Add(vertexDefModel.EvaluateModelConstraints(ctx), 1.0f); return cost; };
4381 Объявляет — GaussNewtonSolver<float>::Settings vertexSolverSettings;
4382 Записывает в vertexSolverSettings.reg значение refinementSettings["vertexReg"].Value<float>()
4383 Записывает в vertexSolverSettings.residualErrorStoppingCriterion значение 1e-4f
4384 Записывает в vertexSolverSettings.useDenseJtJAccumulation значение false
4386 Объявляет — const int totalIters = refinementSettings["iterations"].Value<int>();
4387 Объявляет — Timer refineTimer;
4389 Записывает в vertexSolverSettings.iterations значение totalIters
4390 Вызывает vertexSolver.Solve(vertexCostFunction, vertexContext, vertexSolverSettings)
4391 Вызывает LOG_INFO("RefineVertices completed in {} ms", refineTimer.Current())
4393 Объявляет — const Eigen::Matrix<float, 3, -1> optimizedVertices = vertexDefModel.DeformedVertices();
4394 Объявляет — const Eigen::Matrix<float, 3, -1> newDeltas = m->rigGeometry->EvaluateInverseSkinning(0, *geometryState, optimizedVertices) - m->rigGeometry->EvaluateInverseSkinning(0, *geometryState, geometryState->Vertices().Matrix());
4397 Если (state.m->VertexDeltas.cols() == newDeltas.cols() && fitWeights.size() == newDeltas.cols() && haveVD)
4404   Цикл — for (int i = 0; i < static_cast<int>(newDeltas.cols()); ++i)
4405     Обновляет state.m->VertexDeltas.col(i) операцией += с fitWeights(i) * newDeltas.col(i)
4407 Иначе
4409   Записывает в state.m->VertexDeltas значение newDeltas
```

<a id="sym-497334"></a>

## BodyShapeEditor::RefineVertices::__anon849f52d82002

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4351 · function

```
BodyShapeEditor::RefineVertices::__anon849f52d82002(Context<float>* ctx)
```

Лямбда AST · строки 4351–4379

```
4350 Захват лямбды — [&]
4352 Объявляет — Cost<float> cost;
4354 Объявляет — DiffDataMatrix<float, 3, -1> deformedVertices = vertexDefModel.EvaluateVertices(ctx);
4355 Объявляет — DiffDataMatrix<float, 3, -1> scaledDeformedVertices = ScaleVertices(deformedVertices, uniformScale);
4357 Объявляет — Eigen::VectorXi allIndices(numVertices);
4358 Цикл — for (int i = 0; i < numVertices; ++i)
4359   Записывает в allIndices[i] значение i
4361 Вызывает cost.Add(PointPointConstraintFunction<float, 3>::Evaluate( scaledDeformedVertices, allIndices, initialTargetPositions, fitWeights, refinementSettings["vertexWeight"].Value<float>()), 1.0f, "vertex_correspondence")
4366 Вызывает AddKeypointConstraints(cost, scaledDeformedVertices, keypointCorrespondences, solveConfig.vertexMask, refinementSettings["keypoint"].Value<float>())
4369 Вызывает AddViewport2DConstraints(cost, scaledDeformedVertices, nullptr, nullptr, viewportConstraints2D, solveConfig.vertexMask, Eigen::VectorXf(), 0.0f)
4373 Вызывает AddLandmark2DConstraints(cost, scaledDeformedVertices, poseGeometryMesh.VertexNormals(), landmarkConstraints2D, refinementSettings["landmark2D"].Value<float>())
4376 Вызывает cost.Add(vertexDefModel.EvaluateModelConstraints(ctx), 1.0f)
4378 Возвращает cost
```

<a id="sym-497335"></a>

## BodyShapeEditor::SetNeutralJointsTranslations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4413 · function

```
void BodyShapeEditor::SetNeutralJointsTranslations(State & state,const Eigen::Ref<const Eigen::Matrix<float,3,-1>> InJoints)
```

AST · строки 4413–4433

```
4418 Объявляет — const float scaleFactor = (state.m->ScaleFactor != 0.0f) ? state.m->ScaleFactor : 1.0f;
4419 Объявляет — const float vds = (state.m->VertexDeltaScale != 0.0f) ? state.m->VertexDeltaScale : 1.0f;
4420 Объявляет — const float invScale = 1.0f / (scaleFactor * vds);
4422 Объявляет — const size_t numJoints = state.GetJointBindMatrices().size();
4423 Если (state.m->JointDeltas.cols() != static_cast<int>(numJoints))
4425   Записывает в state.m->JointDeltas значение Eigen::Matrix<float, 3, -1>::Zero(3, (int)numJoints)
4427 Цикл — for (size_t i = 0; i < numJoints && (int)i < InJoints.cols(); ++i)
4429   Обновляет state.m->JointDeltas.col(i) операцией += с invScale * (InJoints.col(i) - state.GetJointBindMatrices()[i].translation())
4432 Вызывает EvaluateState(state)
```

<a id="sym-497336"></a>

## BodyShapeEditor::SetNeutralJointRotations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4435 · function

```
void BodyShapeEditor::SetNeutralJointRotations(State & state,av::ConstArrayView<float> inJointRotations)
```

AST · строки 4435–4464

```
4437 Объявляет — std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& jointMatrices = state.m->JointBindMatrices;
4438 Объявляет — std::vector<float> jointRotations;
4439 Вызывает jointRotations.resize(m->rigGeometry->NumJoints() * 3)
4440 Объявляет — const auto getJointParent = [this](std::uint16_t jointIndex) { return m->rigGeometry->GetJointParentIndices()[jointIndex]; };
4444 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < m->rigGeometry->NumJoints(); jointIndex++)
4446   Объявляет — Eigen::Transform<float, 3, Eigen::Affine>& localTransform = jointMatrices[jointIndex];
4447   Объявляет — const int parentJointIndex = getJointParent(jointIndex);
4448   Если (parentJointIndex > -1)
4450     Объявляет — auto parentTransform = jointMatrices[parentJointIndex];
4451     Записывает в localTransform значение parentTransform.inverse() * jointMatrices[jointIndex]
4453   Иначе
4455     Записывает в localTransform значение jointMatrices[jointIndex]
4457   Объявляет — Eigen::Matrix<float, 3, 3> InJointRotation = EulerXYZ(inJointRotations[jointIndex * 3 + 0], inJointRotations[jointIndex * 3 + 1], inJointRotations[jointIndex * 3 + 2]);
4458   Записывает в localTransform.linear() значение InJointRotation
4459   Если (parentJointIndex > -1)
4461     Записывает в localTransform значение jointMatrices[parentJointIndex] * localTransform
```

<a id="sym-497337"></a>

## BodyShapeEditor::SetNeutralJointRotations::__anon849f52d82102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4441 · function

```
BodyShapeEditor::SetNeutralJointRotations::__anon849f52d82102(std::uint16_t jointIndex)
```

Лямбда AST · строки 4441–4443

```
4440 Захват лямбды — [this]
4442 Возвращает m->rigGeometry->GetJointParentIndices()[jointIndex]
```

<a id="sym-497338"></a>

## BodyShapeEditor::VolumetricallyFitHandAndFeetJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4466 · function

```
void BodyShapeEditor::VolumetricallyFitHandAndFeetJoints(State & State)
```

AST · строки 4466–4521

```
4468 Объявляет — auto translationEstimates = m->jointEstimator.EstimateJointWorldTranslations(State.m->RigMeshes[0].Vertices());
4469 Объявляет — const std::vector<int>& jointHierarchy = m->rigGeometry->GetJointParentIndices();
4470 Объявляет — const std::vector<std::string>& jointNames = m->rigGeometry->GetJointNames();
4471 Объявляет — const int n = static_cast<int>(jointHierarchy.size());
4473 Объявляет — std::unordered_map<std::string, int> nameToIdx;
4474 Вызывает nameToIdx.reserve(n)
4475 Цикл — for (int i = 0; i < n; ++i)
4477   Вызывает nameToIdx.emplace(jointNames[i], i)
4479 Объявляет — std::vector<int> jointIndicesToUpdate;
4480 Объявляет — std::vector<char> mark(n, 0);
4481 Объявляет — auto markIfFound = [&](const char* nm){ auto it = nameToIdx.find(nm); if (it != nameToIdx.end()) { mark[it->second] = 1; jointIndicesToUpdate.push_back(it->second); } };
4489 Вызывает markIfFound("hand_l")
4490 Вызывает markIfFound("hand_r")
4491 Вызывает markIfFound("foot_l")
4492 Вызывает markIfFound("foot_r")
4494 Цикл — for (int i = 0; i < n; ++i)
4495   Объявляет — int p = jointHierarchy[i];
4496   Если (mark[i] != 1 && p > 0 && mark[p] == 1)
4498     Записывает в mark[i] значение 1
4499     Вызывает jointIndicesToUpdate.push_back(i)
4503 Объявляет — std::vector<Eigen::Transform<float, 3, Eigen::Affine>> jointMatrices = State.GetJointBindMatrices();
4504 Объявляет — Eigen::Matrix<float, 3, -1> jointPositions(3, (int)jointMatrices.size());
4505 Цикл — for (size_t i = 0; i < m->rigGeometry->GetBindMatrices().size(); ++i)
4507   Записывает в jointPositions.col(i) значение jointMatrices[i].translation()
4509 Перебор — for (int i : jointIndicesToUpdate)
4510   Записывает в jointPositions.col(i) значение translationEstimates.col(i)
4511   Записывает в jointMatrices[i].translation() значение translationEstimates.col(i)
4513 Вызывает SetNeutralJointsTranslations(State, jointPositions)
4515 Вызывает jointIndicesToUpdate.push_back(jointHierarchy[nameToIdx["hand_l"]])
4516 Вызывает jointIndicesToUpdate.push_back(jointHierarchy[nameToIdx["hand_r"]])
4517 Вызывает jointIndicesToUpdate.push_back(jointHierarchy[nameToIdx["foot_l"]])
4518 Вызывает jointIndicesToUpdate.push_back(jointHierarchy[nameToIdx["foot_r"]])
4519 Вызывает m->jointEstimator.FixJointOrients(*m->rigGeometry, State.m->JointBindMatrices, State.GetMesh(0).Vertices())
```

<a id="sym-497339"></a>

## BodyShapeEditor::VolumetricallyFitHandAndFeetJoints::__anon849f52d82202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4481 · function

```
BodyShapeEditor::VolumetricallyFitHandAndFeetJoints::__anon849f52d82202(const char* nm)
```

Лямбда AST · строки 4481–4488

```
4481 Захват лямбды — [&]
4482 Объявляет — auto it = nameToIdx.find(nm);
4483 Если (it != nameToIdx.end())
4485   Записывает в mark[it->second] значение 1
4486   Вызывает jointIndicesToUpdate.push_back(it->second)
```

<a id="sym-497340"></a>

## BodyShapeEditor::SetNeutralMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4523 · function

```
bool BodyShapeEditor::SetNeutralMesh(State & state,const Eigen::Ref<const Eigen::Matrix<float,3,-1>> inMesh) const
```

AST · строки 4523–4622

```
4536 Если (inMesh.cols() == 0)
4538   Вызывает LOG_WARNING("SetNeutralMesh: Input mesh is empty (no vertices)")
4539   Возвращает false
4543 Если (m->bodyToCombinedMapping.empty())
4545   Вызывает LOG_WARNING("SetNeutralMesh: bodyToCombinedMapping is not set up")
4546   Возвращает false
4549 Объявляет — const float scaleFactor = (state.m->ScaleFactor != 0.0f) ? state.m->ScaleFactor : 1.0f;
4550 Объявляет — const float vds = (state.m->VertexDeltaScale != 0.0f) ? state.m->VertexDeltaScale : 1.0f;
4551 Объявляет — const auto& mapping = m->bodyToCombinedMapping[0];
4553 Объявляет — State canonicalCopy(state);
4554 Записывает в canonicalCopy.m->FloorOffsetApplied значение false
4555 Записывает в canonicalCopy.m->EvaluatePose значение true
4556 Вызывает EvaluateState(canonicalCopy, CalcStrategy::Auto, /*isEvaluatingPose=*/true)
4559 Если (canonicalCopy.m->RigMeshes.empty())
4561   Вызывает LOG_WARNING("SetNeutralMesh: RigMeshes is empty after EvaluateState (model not loaded?)")
4562   Возвращает false
4565 Объявляет — const Eigen::Matrix<float, 3, -1>& currentMesh = canonicalCopy.m->RigMeshes[0].Vertices();
4567 Если (state.m->VertexDeltas.cols() != currentMesh.cols())
4569   Записывает в state.m->VertexDeltas значение Eigen::Matrix<float, 3, -1>::Zero(3, currentMesh.cols())
4577 Объявляет — BodyGeometry<float>::State geometryState;
4578 Объявляет — const DiffData<float> rawControls = m->poseLogic->EvaluateRawControls(canonicalCopy.m->GuiControls);
4579 Объявляет — const DiffData<float> joints = m->poseLogic->EvaluateJoints(0, rawControls);
4580 Объявляет — const DiffData<float> rbfPsd = m->rbfLogic->EvaluatePoseControlsFromJoints(joints, true);
4581 Объявляет — const DiffData<float> rbfJoints = m->poseLogic->EvaluateRbfJoints(0, rbfPsd);
4582 Объявляет — const DiffData<float> twistedJoints = m->twistSwingLogic->EvaluateJointsFromJoints(joints + rbfJoints);
4583 Вызывает m->rigGeometry->EvaluateBodyGeometry(0, twistedJoints, rawControls, geometryState)
4585 Объявляет — const Eigen::Matrix<float, 3, -1> currentBind = m->rigGeometry->EvaluateInverseSkinning(0, geometryState, currentMesh / scaleFactor);
4588 Если (inMesh.cols() == static_cast<int>(mapping.size()))
4592   Объявляет — Eigen::Matrix<float, 3, -1> inMeshCombined = currentMesh;
4593   Цикл — for (size_t i = 0; i < mapping.size(); ++i)
4595     Объявляет — const int ci = mapping[i];
4596     Если (ci >= 0 && ci < (int)inMeshCombined.cols())
4597       Записывает в inMeshCombined.col(ci) значение inMesh.col(i)
4599   Объявляет — const Eigen::Matrix<float, 3, -1> targetBind = m->rigGeometry->EvaluateInverseSkinning(0, geometryState, inMeshCombined / scaleFactor);
4601   Цикл — for (size_t i = 0; i < mapping.size(); ++i)
4603     Объявляет — const int ci = mapping[i];
4604     Если (ci >= 0 && ci < (int)state.m->VertexDeltas.cols())
4605       Обновляет state.m->VertexDeltas.col(ci) операцией += с (targetBind.col(ci) - currentBind.col(ci)) / vds
4608 Иначе
4608   Если (inMesh.cols() == currentMesh.cols())
4610     Объявляет — const Eigen::Matrix<float, 3, -1> targetBind = m->rigGeometry->EvaluateInverseSkinning(0, geometryState, Eigen::Matrix<float, 3, -1>(inMesh) / scaleFactor);
4612     Обновляет state.m->VertexDeltas операцией += с (targetBind - currentBind) / vds
4614   Иначе
4616     Вызывает LOG_WARNING("SetNeutralMesh: Input mesh has {} vertices but expected {} (mapping size) or {} (base mesh size)", inMesh.cols(), mapping.size(), currentMesh.cols())
4618     Возвращает false
4620 Вызывает EvaluateState(state)
4621 Возвращает true
```

<a id="sym-497341"></a>

## BodyShapeEditor::ResetPoseGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4624 · function

```
void BodyShapeEditor::ResetPoseGuiControls(State & State)
```

AST · строки 4624–4636

```
4626 Объявляет — auto guiControls = State.GetGuiControls();
4627 Цикл — for (int i = 0; i < GetGuiControlNames().size(); ++i)
4629   Объявляет — const auto& guiControlName = GetGuiControlNames()[i];
4630   Если (guiControlName.starts_with("pose_"))
4632     Записывает в guiControls[i] значение 0.0
4635 Вызывает State.SetGuiControls(guiControls)
```

<a id="sym-497342"></a>

## BodyShapeEditor::ResetFaceState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4638 · function

```
void BodyShapeEditor::ResetFaceState(State & State)
```

AST · строки 4638–4649

```
4640 Если (State.m->faceState)
4642   Вызывает State.m->faceState.reset()
4643   Если (m->facePatchBlendModel)
4645     Записывает в State.m->faceState значение m->facePatchBlendModel->CreateState()
4648 Вызывает EvaluateState(State)
```

<a id="sym-497343"></a>

## BodyShapeEditor::ClearJointDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4651 · function

```
void BodyShapeEditor::ClearJointDeltas(State & State)
```

AST · строки 4651–4655

```
4653 Вызывает State.m->JointDeltas.setZero()
4654 Вызывает EvaluateState(State)
```

<a id="sym-497344"></a>

## BodyShapeEditor::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4657 · function

```
void BodyShapeEditor::Init(std::shared_ptr<BodyLogic<float>> bodyLogic,std::shared_ptr<BodyGeometry<float>> combinedBodyArchetypeGeometry,std::shared_ptr<RigLogic<float>> CombinedBodyRigLogic,std::shared_ptr<BodyGeometry<float>> bodyGeometry,av::ConstArrayView<BodyMeasurement> contours,const std::vector<std::map<std::string,std::map<std::string,float>>> & jointSkinningWeightLodPropagationMap,const std::vector<int> & maxSkinWeightsPerVertexForEachLod,std::shared_ptr<const LodGeneration<float>> combinedLodGenerationData,const std::map<std::string,VertexWeights<float>> & partWeights)
```

AST · строки 4657–4976

```
4667 Вызывает m->minMeasurementInput.clear()
4668 Вызывает m->maxMeasurementInput.clear()
4669 Вызывает m->variableMinMeasurementInput.clear()
4670 Вызывает m->variableMaxMeasurementInput.clear()
4671 Записывает в m->heightConstraintIndex значение -1
4672 Записывает в m->numBaseRawControls значение bodyLogic->NumRawControls()
4673 Записывает в m->numBaseGuiControls значение bodyLogic->NumGUIControls()
4675 Если (!m->poseLogic || m->poseLogic->NumRawControls() == bodyLogic->NumRawControls())
4677   Записывает в m->poseLogic значение bodyLogic
4680 Записывает в m->rigGeometry значение bodyGeometry
4681 Записывает в m->combinedBodyArchetypeRigGeometry значение combinedBodyArchetypeGeometry
4682 Записывает в m->combinedLodGenerationData значение combinedLodGenerationData
4683 Записывает в m->partWeights значение partWeights
4684 Записывает в m->rbfControlOffset значение CombinedBodyRigLogic->NumRawControls() + CombinedBodyRigLogic->NumMLControls() + CombinedBodyRigLogic->NumPsdControls()
4685 Если (!m->threadPool)
4687   Записывает в m->threadPool значение TaskThreadPool::GlobalInstance(true)
4690 Вызывает m->rigGeometry->SetThreadPool(m->threadPool)
4692 Вызывает m->Constraints.assign(contours.begin(), contours.end())
4694 Объявляет — const std::vector<std::string>& guiControlNames = m->poseLogic->GuiControlNames();
4695 Объявляет — const std::vector<std::string>& rawControlNames = m->poseLogic->RawControlNames();
4696 Если (CombinedBodyRigLogic)
4698   Записывает в m->jointGroupInputIndices значение CombinedBodyRigLogic->GetJointGroupInputIndices()
4699   Записывает в m->jointGroupOutputIndices значение CombinedBodyRigLogic->GetJointGroupOutputIndices()
4700   Записывает в m->jointGroupLODs значение CombinedBodyRigLogic->GetJointGroupLODs()
4703 Вызывает m->localIndices.clear()
4704 Вызывает m->localShapeIndices.clear()
4705 Вызывает m->localSkeletonIndices.clear()
4706 Вызывает m->globalIndices.clear()
4707 Вызывает m->poseIndices.clear()
4709 Цикл — for (int i = 0; i < int(guiControlNames.size()); ++i)
4711   Объявляет — const std::string& name = guiControlNames[i];
4712   Если (name.find("global_") != name.npos)
4714     Вызывает m->globalIndices.emplace_back(i)
4716   Иначе
4716     Если (name.find("local_") != name.npos)
4718       Вызывает m->localIndices.emplace_back(i)
4720       Если (name.find("local_joint") != name.npos && name.ends_with("_0"))
4722         Вызывает m->localSkeletonIndices.emplace_back(i)
4724       Иначе
4726         Вызывает m->localShapeIndices.emplace_back(i)
4729     Иначе
4729       Если (name.find("pose_") != name.npos)
4731         Вызывает m->poseIndices.emplace_back(i)
4733       Иначе
4735         Вызывает CARBON_CRITICAL("unknown control \"{}\"", name)
4740 Вызывает m->rawLocalIndices.clear()
4741 Вызывает m->rawPoseIndices.clear()
4743 Цикл — for (int i = 0; i < int(rawControlNames.size()); ++i)
4745   Объявляет — const std::string& name = rawControlNames[i];
4746   Если (name.find("local_") != name.npos)
4748     Вызывает m->rawLocalIndices.emplace_back(i)
4750   Иначе
4750     Если (name.find("pose_driver_") != name.npos)
4752       Вызывает m->rawPoseIndices.emplace_back(i)
4754     Иначе
4754       Если (name.find("pose_rigid_") != name.npos)
4757         Переходит к следующей итерации — continue;
4759       Иначе
4761         Вызывает CARBON_CRITICAL("unknown raw control \"{}\"", name)
4767 Объявляет — Eigen::SparseMatrix<float, Eigen::ColMajor> invertedJointMatrix = m->poseLogic->GetJointMatrix(0);
4769 Объявляет — std::map<std::string, std::vector<int>> skeletonPcaControls;
4770 Объявляет — std::map<std::string, std::vector<int>> shapePcaControls;
4771 Объявляет — std::map<std::string, std::string> symmetricPartMapping;
4772 Объявляет — std::set<std::string> regionNamesSet;
4773 Объявляет — std::vector<int> jointControls;
4774 Объявляет — std::vector<int> shapeControls;
4775 Цикл — for (int i = 0; i < int(rawControlNames.size()); ++i)
4777   Объявляет — std::string name = rawControlNames[i];
4778   Объявляет — size_t suffixPos = name.find_last_of('_');
4779   Если (suffixPos != std::string::npos)
4781     Записывает в name значение name.substr(0, suffixPos)
4783   Объявляет — const bool isLeft = StringEndsWith(name, "_l");
4784   Объявляет — const bool isRight = StringEndsWith(name, "_r");
4786   Объявляет — const bool isPose = StringStartsWith(name, "pose");
4787   Объявляет — std::string partname = name;
4788   Если (StringStartsWith(name, "local_joint_"))
4791     Записывает в partname значение ReplaceSubstring(partname, "local_", "")
4792     Вызывает skeletonPcaControls[partname].push_back(i)
4793     Вызывает jointControls.push_back(i)
4795     Объявляет — auto regionName = ReplaceSubstring(partname, "joint_", "");
4796     Цикл — for (Eigen::SparseMatrix<float, Eigen::ColMajor>::InnerIterator it(invertedJointMatrix, i); it; ++it)
4798       Вызывает m->regionToJoints[regionName].emplace(static_cast<int>(it.row() / 9))
4801   Иначе
4801     Если (StringStartsWith(name, "local_"))
4804       Записывает в partname значение ReplaceSubstring(partname, "local_", "")
4805       Вызывает shapePcaControls[partname].push_back(i)
4806       Вызывает shapeControls.push_back(i)
4808     Иначе
4808       Если (!isPose)
4810         Вызывает LOG_ERROR("unknown control {}", rawControlNames[i])
4813   Если (!isPose)
4815     Если (isLeft)
4817       Записывает в symmetricPartMapping[partname] значение partname.substr(0, partname.size() - 2) + "_r"
4819     Иначе
4819       Если (isRight)
4821         Записывает в symmetricPartMapping[partname] значение partname.substr(0, partname.size() - 2) + "_l"
4823       Иначе
4825         Записывает в symmetricPartMapping[partname] значение partname
4827     Вызывает regionNamesSet.insert(partname)
4830 Записывает в m->skeletonPcaControls значение skeletonPcaControls
4831 Записывает в m->shapePcaControls значение shapePcaControls
4832 Записывает в m->symmetricPartMapping значение symmetricPartMapping
4833 Записывает в m->regionNames значение std::vector<std::string>(regionNamesSet.begin(), regionNamesSet.end())
4835 Записывает в m->rawToGuiControls значение std::vector<int>(rawControlNames.size(), -1)
4836 Записывает в m->guiToRawControls значение std::vector<int>(guiControlNames.size(), -1)
4837 Цикл — for (int i = 0; i < (int)rawControlNames.size(); ++i)
4839   Записывает в m->rawToGuiControls[i] значение GetItemIndex<std::string>(m->poseLogic->GuiControlNames(), rawControlNames[i])
4841 Цикл — for (int i = 0; i < (int)guiControlNames.size(); ++i)
4843   Записывает в m->guiToRawControls[i] значение GetItemIndex<std::string>(m->poseLogic->RawControlNames(), guiControlNames[i])
4847 Записывает в m->guiToRawMappingMatrix значение Eigen::SparseMatrix<float, Eigen::RowMajor>(m->poseLogic->NumRawControls(), m->poseLogic->NumGUIControls())
4848 Перебор — for (const auto& mapping : m->poseLogic->GuiToRawMapping())
4850   Обновляет m->guiToRawMappingMatrix.coeffRef(mapping.outputIndex, mapping.inputIndex) операцией += с mapping.slope
4851   Если (mapping.cut != 0)
4853     Вызывает CARBON_CRITICAL("invalid cut value {}", mapping.cut)
4856 Вызывает m->guiToRawMappingMatrix.makeCompressed()
4859 Объявляет — Eigen::MatrixXf A = Eigen::MatrixXf(m->guiToRawMappingMatrix)(Eigen::all, m->globalIndices);
4860 Записывает в m->rawToGlobalGuiControlsSolveMatrix значение (A.transpose() * A).inverse() * A.transpose()
4863 Вызывает m->meshTriangles.resize(NumLODs())
4865 Объявляет — Mesh<float> triMesh = m->rigGeometry->GetMesh(0);
4866 Вызывает triMesh.Triangulate()
4867 Записывает в m->meshTriangles[0] значение triMesh.Triangles()
4868 Записывает в m->triTopology значение std::make_shared<Mesh<float>>(triMesh)
4869 Записывает в m->heTopology значение std::make_shared<HalfEdgeMesh<float>>(triMesh)
4871 Если (m->combinedBodyArchetypeRigGeometry)
4873   Цикл — for (size_t i = 1; i < static_cast<size_t>(NumLODs()); ++i)
4875     Записывает в triMesh значение m->combinedBodyArchetypeRigGeometry->GetMesh(static_cast<int>(i))
4876     Вызывает triMesh.Triangulate()
4877     Записывает в m->meshTriangles[i] значение triMesh.Triangles()
4881 Записывает в m->symControls значение std::make_unique<SymmetricControls<float>>(*m->poseLogic)
4882 Объявляет — BoundedVectorVariable<float> pose { m->poseLogic->NumGUIControls() };
4883 Объявляет — Eigen::VectorXf guiWeight = Eigen::VectorXf::Zero(m->poseLogic->NumGUIControls());
4884 Перебор — for (const auto& index : m->localIndices)
4886   Записывает в guiWeight[index] значение 1.0f
4888 Перебор — for (const auto& index : m->globalIndices)
4890   Записывает в guiWeight[index] значение 0.33f
4892 Записывает в m->gwm значение SparseMatrix<float>(guiWeight.size(), guiWeight.size())
4893 Вызывает m->gwm.setIdentity()
4894 Записывает в m->gwm.diagonal() значение guiWeight
4896 Записывает в m->maxSkinWeights значение maxSkinWeightsPerVertexForEachLod
4898 Записывает в m->jointSkinningWeightLodPropagationMap значение jointSkinningWeightLodPropagationMap
4902 Объявляет — Eigen::MatrixXf identityEvaluationMatrix = Eigen::MatrixXf::Zero(m->rigGeometry->GetMesh(0).NumVertices() * 3, (int)m->rawLocalIndices.size());
4903 Объявляет — Eigen::MatrixXf jointEvaluationMatrix = Eigen::MatrixXf::Zero(m->rigGeometry->GetBindMatrices().size() * 3, (int)m->rawLocalIndices.size());
4904 Объявляет — Eigen::VectorXf zeroRawControls = Eigen::VectorXf::Zero(m->poseLogic->NumRawControls());
4905 Объявляет — DiffData<float> zeroJoints = m->poseLogic->EvaluateJoints(0, zeroRawControls);
4906 Объявляет — BodyGeometry<float>::State zeroState;
4907 Вызывает m->rigGeometry->EvaluateBodyGeometry(0, zeroJoints, zeroRawControls, zeroState)
4908 Объявляет — Eigen::Matrix3Xf zeroVertices = zeroState.Vertices().Matrix();
4910 Объявляет — auto calcVertexEvalMatrices = [&](int start, int end) { const auto& blendShapeMap = m->rigGeometry->GetBlendshapeMap(0); const auto& blendShapes = m->rigGeometry->GetBlendshapeMatrix(0); for (int i = start; i < end; ++i) { const int rawControlIndex = shapeControls[i]; identityEvaluationMatrix.col(rawControlIndex) = blendShapes.col(blendShapeMap[rawControlIndex]); } };
4921 Объявляет — auto calcJointMatrices = [&](int start, int end) { BodyGeometry<float>::State geometryState; for (int i = start; i < end; ++i) { const int rawControlIndex = jointControls[i]; Eigen::VectorXf rawControls = Eigen::VectorXf::Zero(m->poseLogic->NumRawControls()); rawControls[rawControlIndex] = 1.0f; DiffData<float> joints = m->poseLogic->EvaluateJoints(0, rawControls); m->rigGeometry->EvaluateBodyGeometry(0, joints, rawControls, geometryState); identityEvaluationMatrix.col(rawControlIndex) = (geometryState.Vertices().Matrix() - zeroVertices).reshaped(); for (int ji = 0; ji < (int)geometryState.GetWorldMatrices().size(); ++ji) { jointEvaluationMatrix.col(rawControlIndex).segment(3 * ji, 3) = geometryState.GetWorldMatrices()[ji].translation() - m->rigGeometry->GetBindMatrices()[ji].translation(); } } };
4939 Вызывает m->threadPool->AddTaskRangeAndWait((int)jointControls.size(), calcJointMatrices)
4940 Вызывает m->threadPool->AddTaskRangeAndWait((int)shapeControls.size(), calcVertexEvalMatrices)
4941 Записывает в m->identityVertexEvaluationMatrix значение identityEvaluationMatrix.sparseView(0, 0)
4942 Вызывает m->identityVertexEvaluationMatrix.makeCompressed()
4944 Записывает в m->identityJointEvaluationMatrix значение jointEvaluationMatrix.sparseView(0, 0)
4945 Вызывает m->identityJointEvaluationMatrix.makeCompressed()
4948 Объявляет — const auto& symToGuiMat = m->symControls->SymmetricToGuiControlsMatrix();
4949 Объявляет — const auto& guiToRawMat = m->guiToRawMappingMatrix;
4950 Объявляет — Eigen::SparseMatrix<float, Eigen::RowMajor> rawLocalIndicesMat(m->rawLocalIndices.size(), m->rawLocalIndices.size());
4951 Цикл — for (int i = 0; i < m->rawLocalIndices.size(); ++i)
4953   Записывает в rawLocalIndicesMat.coeffRef(i, m->rawLocalIndices[i]) значение 1.0f
4955 Вызывает rawLocalIndicesMat.makeCompressed()
4956 Записывает в m->symmetricIdentityVertexEvaluationMatrix значение m->identityVertexEvaluationMatrix * (rawLocalIndicesMat * guiToRawMat * symToGuiMat)
4959 Записывает в m->Constraints значение CreateState()->m->Constraints
4962 Цикл — for (size_t i = 0; i < m->Constraints.size(); ++i)
4964   Если (m->Constraints[i].GetName() == "Height")
4966     Записывает в m->floorIndex значение m->Constraints[i].GetVertexIDs().front()
4967     Перебор — for (int vID : m->Constraints[i].GetVertexIDs())
4969       Если (m->rigGeometry->GetMesh(0).Vertices().col(vID)[1] < m->rigGeometry->GetMesh(0).Vertices().col(m->floorIndex)[1])
4971         Записывает в m->floorIndex значение vID
```

<a id="sym-497345"></a>

## BodyShapeEditor::Init::__anon849f52d82302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4911 · function

```
BodyShapeEditor::Init::__anon849f52d82302(int start, int end)
```

Лямбда AST · строки 4911–4919

```
4910 Захват лямбды — [&]
4912 Объявляет — const auto& blendShapeMap = m->rigGeometry->GetBlendshapeMap(0);
4913 Объявляет — const auto& blendShapes = m->rigGeometry->GetBlendshapeMatrix(0);
4914 Цикл — for (int i = start; i < end; ++i)
4916   Объявляет — const int rawControlIndex = shapeControls[i];
4917   Записывает в identityEvaluationMatrix.col(rawControlIndex) значение blendShapes.col(blendShapeMap[rawControlIndex])
```

<a id="sym-497346"></a>

## BodyShapeEditor::Init::__anon849f52d82402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4922 · function

```
BodyShapeEditor::Init::__anon849f52d82402(int start, int end)
```

Лямбда AST · строки 4922–4937

```
4921 Захват лямбды — [&]
4923 Объявляет — BodyGeometry<float>::State geometryState;
4924 Цикл — for (int i = start; i < end; ++i)
4926   Объявляет — const int rawControlIndex = jointControls[i];
4927   Объявляет — Eigen::VectorXf rawControls = Eigen::VectorXf::Zero(m->poseLogic->NumRawControls());
4928   Записывает в rawControls[rawControlIndex] значение 1.0f
4929   Объявляет — DiffData<float> joints = m->poseLogic->EvaluateJoints(0, rawControls);
4930   Вызывает m->rigGeometry->EvaluateBodyGeometry(0, joints, rawControls, geometryState)
4931   Записывает в identityEvaluationMatrix.col(rawControlIndex) значение (geometryState.Vertices().Matrix() - zeroVertices).reshaped()
4932   Цикл — for (int ji = 0; ji < (int)geometryState.GetWorldMatrices().size(); ++ji)
4934     Записывает в jointEvaluationMatrix.col(rawControlIndex).segment(3 * ji, 3) значение geometryState.GetWorldMatrices()[ji].translation() - m->rigGeometry->GetBindMatrices()[ji].translation()
```

<a id="sym-497347"></a>

## BodyShapeEditor::GetBodyLogic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4978 · function

```
std::shared_ptr<BodyLogic<float>> BodyShapeEditor::GetBodyLogic() const
```

AST · строки 4978–4978

```
4978 Возвращает m->poseLogic
```

<a id="sym-497348"></a>

## BodyShapeEditor::GetGuiControlNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4980 · function

```
const std::vector<std::string> & BodyShapeEditor::GetGuiControlNames() const
```

Возвращает результат m->poseLogic->GuiControlNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4980–4980

```
4980 Возвращает m->poseLogic->GuiControlNames()
```

<a id="sym-497349"></a>

## BodyShapeEditor::GetRawControlNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4981 · function

```
const std::vector<std::string> & BodyShapeEditor::GetRawControlNames() const
```

Возвращает результат m->poseLogic->RawControlNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4981–4981

```
4981 Возвращает m->poseLogic->RawControlNames()
```

<a id="sym-497350"></a>

## ReadBodyToCombinedMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 4983 · function

```
std::vector<std::vector<int>> ReadBodyToCombinedMapping(const JsonElement & json)
```

AST · строки 4983–5004

```
4985 Объявляет — std::vector<std::vector<int>> mappings {};
4987 Если (!json.Contains("body_to_combined"))
4989   Вызывает CARBON_CRITICAL("Invalid json file. Missing \"body_to_combined\" mapping.")
4992 Объявляет — const std::uint16_t LODCount = 4u;
4994 Если (json["body_to_combined"].Size() == LODCount)
4996   Записывает в mappings значение json["body_to_combined"].Get<std::vector<std::vector<int>>>()
4998 Иначе
5000   Вызывает mappings.push_back(json["body_to_combined"].Get<std::vector<int>>())
5001   Вызывает mappings.resize(LODCount)
5003 Возвращает mappings
```

<a id="sym-497351"></a>

## ReadKeypoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5006 · function

```
std::vector<BodyShapeEditor::Keypoint> ReadKeypoints(const JsonElement & json)
```

AST · строки 5006–5030

```
5008 Объявляет — std::vector<BodyShapeEditor::Keypoint> keypoints {};
5010 Если (!json.Contains("keypoints"))
5012   Вызывает CARBON_CRITICAL("Invalid json file. Missing \"keypoints\" mapping.")
5015 Объявляет — const auto& keyPointsJson = json["keypoints"].Array();
5016 Перебор — for (const auto& keyPoint : keyPointsJson)
5018   Объявляет — BodyShapeEditor::Keypoint kp;
5019   Если (keyPoint.Contains("index"))
5021     Записывает в kp.index значение keyPoint["index"].Get<int>()
5023   Если (keyPoint.Contains("name"))
5025     Записывает в kp.name значение keyPoint["name"].String()
5027   Вызывает keypoints.push_back(kp)
5029 Возвращает keypoints
```

<a id="sym-497352"></a>

## ReadFitToTargetIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5032 · function

```
std::vector<int> ReadFitToTargetIndices(const JsonElement & json)
```

AST · строки 5032–5039

```
5034 Если (!json.Contains("fit_to_target_indices"))
5036   Возвращает {}
5038 Возвращает json["fit_to_target_indices"].Get<std::vector<int>>()
```

<a id="sym-497353"></a>

## ReadBodyToCombinedMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5041 · function

```
std::vector<std::vector<int>> ReadBodyToCombinedMapping(const std::string & jsonString)
```

AST · строки 5041–5045

```
5043 Объявляет — const JsonElement json = ReadJson(jsonString);
5044 Возвращает ReadBodyToCombinedMapping(json)
```

<a id="sym-497354"></a>

## BodyShapeEditor::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5047 · function

```
void BodyShapeEditor::Init(const dna::Reader * reader,trio::BoundedIOStream * rbfModelStream,trio::BoundedIOStream * skinModelStream,dna::Reader * InCombinedArchetypeBodyDnaReader,const std::vector<std::map<std::string,std::map<std::string,float>>> & JointSkinningWeightLodPropagationMap,const std::vector<int> & maxSkinWeightsPerVertexForEachLod,std::shared_ptr<const LodGeneration<float>> combinedLodGenerationData)
```

AST · строки 5047–5196

```
5057 Если (!m->threadPool)
5059   Записывает в m->threadPool значение TaskThreadPool::GlobalInstance(true)
5061 Объявляет — auto rigLogic = std::make_shared<BodyLogic<float>>();
5062 Объявляет — auto rigGeometry = std::make_shared<BodyGeometry<float>>(m->threadPool);
5063 Объявляет — std::shared_ptr<BodyGeometry<float>> combinedArchetypeRigGeometry = nullptr;
5064 Объявляет — std::shared_ptr<RigLogic<float>> combinedArchetypeRigLogic;
5065 Если (!rigLogic->Init(reader))
5067   Вызывает CARBON_CRITICAL("failed to decode rig")
5069 Если (!rigGeometry->Init(reader))
5071   Вызывает CARBON_CRITICAL("failed to decode rig")
5073 Если (InCombinedArchetypeBodyDnaReader)
5075   Записывает в combinedArchetypeRigGeometry значение std::make_shared<BodyGeometry<float>>(m->threadPool)
5076   Если (!combinedArchetypeRigGeometry->Init(InCombinedArchetypeBodyDnaReader))
5078     Вызывает CARBON_CRITICAL("failed to decode body archetype")
5080   Записывает в combinedArchetypeRigLogic значение std::make_shared<RigLogic<float>>()
5081   Если (!combinedArchetypeRigLogic->Init(InCombinedArchetypeBodyDnaReader))
5083     Вызывает CARBON_CRITICAL("failed to decode body archetype")
5087 Объявляет — const auto pcaJsonStringView = reader->getMetaDataValue("pca_model");
5088 Объявляет — const JsonElement pcaModelJson = ReadJson(std::string { pcaJsonStringView.data(), pcaJsonStringView.size() });
5089 Объявляет — const std::vector<BodyMeasurement> contours = BodyMeasurement::FromJSON(pcaModelJson, rigGeometry->GetMesh(0).Vertices());
5091 Если (pcaModelJson.Contains("joint_estimator"))
5093   Вызывает m->jointEstimator.Init(pcaModelJson["joint_estimator"])
5096 Если (pcaModelJson.Contains("pose_logic"))
5098   Объявляет — std::vector<std::string> poseLogicLines;
5099   Перебор — for (const auto& line : pcaModelJson["pose_logic"].Array())
5101     Вызывает poseLogicLines.push_back(line.String())
5103   Записывает в m->poseLogic значение PoseLogicFromString(poseLogicLines, rigLogic, rigGeometry, m->jointEstimator.CoreJoints())
5104   Вызывает m->poseLogic->InitRBFJointMatrix(InCombinedArchetypeBodyDnaReader)
5105   Записывает в m->rbfLogic значение std::make_shared<RBFLogic<float>>()
5106   Вызывает m->rbfLogic->Init(InCombinedArchetypeBodyDnaReader)
5107   Записывает в m->twistSwingLogic значение std::make_shared<TwistSwingLogic<float>>()
5108   Вызывает m->twistSwingLogic->Init(InCombinedArchetypeBodyDnaReader, true)
5111 Если (pcaModelJson.Contains("solve_hierarchy"))
5113   Записывает в m->solveSteps значение pcaModelJson["solve_hierarchy"].Get<std::vector<std::pair<std::vector<std::string>, std::vector<std::string>>>>()
5114   Перебор — for (auto& pair : m->solveSteps)
5116     Перебор — for (auto& name : pair.first)
5118       Записывает в name значение BodyMeasurement::GetAlias(name)
5122 Если (pcaModelJson.Contains("model_version"))
5124   Записывает в m->ModelVersion значение pcaModelJson["model_version"].Get<std::string>()
5126 Иначе
5128   Записывает в m->ModelVersion значение "0.4.4"
5131 Объявляет — std::map<std::string, VertexWeights<float>> partWeights;
5132 Если (pcaModelJson.Contains("part_weights"))
5134   Записывает в partWeights значение VertexWeights<float>::LoadAllVertexWeights(pcaModelJson["part_weights"], rigGeometry->GetMesh(0).NumVertices())
5136 Если (skinModelStream == nullptr)
5138   Вызывает m->skinWeightsPCA.ReadFromDNA(reader, "skin_model")
5140 Иначе
5142   Вызывает m->skinWeightsPCA.ReadFromStream(skinModelStream)
5145 Цикл — for (std::uint32_t i = 0; i < reader->getMetaDataCount(); ++i)
5147   Объявляет — auto keyView = reader->getMetaDataKey(i);
5148   Объявляет — const char* prefix = "skin_model-";
5149   Объявляет — size_t prefixLen = std::strlen(prefix);
5150   Если (keyView.size() >= prefixLen && std::strncmp(keyView.data(), prefix, prefixLen) == 0)
5152     Объявляет — auto skinModelVersionView = keyView.subview(prefixLen, keyView.size() - prefixLen);
5153     Объявляет — std::string skinModelVersion {skinModelVersionView.begin(), skinModelVersionView.end()};
5154     Объявляет — SparseMatrixPCA smPCA;
5155     Вызывает smPCA.ReadFromDNA(reader, {keyView.begin(), keyView.end()})
5156     Вызывает m->skinningModels.try_emplace(skinModelVersion, std::move(smPCA))
5160 Если (rbfModelStream == nullptr)
5162   Вызывает m->rbfPCA.ReadFromDNA(reader, "rbf_model")
5164 Иначе
5166   Вызывает m->rbfPCA.ReadFromStream(rbfModelStream)
5168 Вызывает Init(rigLogic, combinedArchetypeRigGeometry, combinedArchetypeRigLogic, rigGeometry, contours, JointSkinningWeightLodPropagationMap, maxSkinWeightsPerVertexForEachLod, combinedLodGenerationData, partWeights)
5178 Записывает в m->bodyToCombinedMapping значение ReadBodyToCombinedMapping(pcaModelJson)
5179 Записывает в m->keypoints значение ReadKeypoints(pcaModelJson)
5180 Записывает в m->fitToTargetIndices значение ReadFitToTargetIndices(pcaModelJson)
5183 Записывает в m->combinedToBodyMapping значение std::vector<std::map<int, int>>(m->bodyToCombinedMapping.size())
5184 Цикл — for (size_t lod = 0; lod < m->bodyToCombinedMapping.size(); ++lod)
5186   Цикл — for (size_t i = 0; i < m->bodyToCombinedMapping[lod].size(); ++i)
5188     Объявляет — const int combinedIndex = m->bodyToCombinedMapping[lod][i];
5189     Записывает в m->combinedToBodyMapping[lod][combinedIndex] значение int(i)
```

<a id="sym-497355"></a>

## BodyShapeEditor::SetFittingVertexIDs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5198 · function

```
void BodyShapeEditor::SetFittingVertexIDs(const std::vector<int> & vertexIds)
```

Выполняет присваивание m->combinedFittingIndices из vertexIds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5198–5198

```
5198 Записывает в m->combinedFittingIndices значение vertexIds
```

<a id="sym-497356"></a>

## BodyShapeEditor::SetNeckSeamVertexIDs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5200 · function

```
void BodyShapeEditor::SetNeckSeamVertexIDs(const std::vector<std::vector<int>> & vertexIds)
```

AST · строки 5200–5224

```
5202 Записывает в m->neckSeamIndices значение vertexIds
5208 Если (!m->facePatchBlendModel && !m->bodyToCombinedMapping.empty() && m->rigGeometry && !m->neckSeamIndices.empty())
5211   Объявляет — const int combinedCount = static_cast<int>(m->rigGeometry->GetMesh(0).Vertices().cols());
5212   Объявляет — const int bodyCount = static_cast<int>(m->bodyToCombinedMapping[0].size());
5213   Объявляет — const int seamCount = static_cast<int>(m->neckSeamIndices[0].size());
5214   Если (combinedCount > bodyCount)
5215     Записывает в m->numFaceVertices значение combinedCount - bodyCount + seamCount
5219 Вызывает m->skinningWeightSnapConfigs.resize(m->combinedBodyArchetypeRigGeometry->GetNumLODs() - 1)
5220 Цикл — for (int lod = 1; lod < m->combinedBodyArchetypeRigGeometry->GetNumLODs(); ++lod)
5222   Записывает в m->skinningWeightSnapConfigs[size_t(lod - 1)] значение m->CalcNeckSeamSkinningWeightsSnapConfig(lod)
```

<a id="sym-497357"></a>

## BodyShapeEditor::SetBodyToCombinedMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5226 · function

```
void BodyShapeEditor::SetBodyToCombinedMapping(int lod,const std::vector<int> & bodyToCombinedMapping)
```

AST · строки 5226–5234

```
5228 Если (lod >= m->bodyToCombinedMapping.size())
5230   Вызывает m->bodyToCombinedMapping.resize(lod + 1u)
5232 Вызывает m->bodyToCombinedMapping[lod].assign(bodyToCombinedMapping.begin(), bodyToCombinedMapping.end())
```

<a id="sym-497358"></a>

## BodyShapeEditor::GetBodyToCombinedMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5236 · function

```
const std::vector<int> & BodyShapeEditor::GetBodyToCombinedMapping(int lod) const
```

Возвращает результат индексирования m->bodyToCombinedMapping значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа m->bodyToCombinedMapping.

Границы Ctags · строки 5236–5239

```
5238 Возвращает m->bodyToCombinedMapping[lod]
```

<a id="sym-497359"></a>

## BodyShapeEditor::Private::SetMinMaxMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5241 · function

```
void BodyShapeEditor::Private::SetMinMaxMeasurements(const State & State)
```

Границы Ctags · строки 5241–5326

```
5243 Вызывает minMeasurementInput.resize(Constraints.size())
5244 Вызывает maxMeasurementInput.resize(Constraints.size())
5245 Вызывает variableMinMeasurementInput.resize(Constraints.size())
5246 Вызывает variableMaxMeasurementInput.resize(Constraints.size())
5248 Объявляет — std::vector<int> missingIndices {};
5249 Цикл — for (int i = 0; i < Constraints.size(); i++)
5251   Записывает в minMeasurementInput[i] значение Constraints[i].GetFixedMinInput()
5252   Записывает в maxMeasurementInput[i] значение Constraints[i].GetFixedMaxInput()
5253   Записывает в variableMinMeasurementInput[i] значение Constraints[i].GetVariableMinInput()
5254   Записывает в variableMaxMeasurementInput[i] значение Constraints[i].GetVariableMaxInput()
5256   Объявляет — bool fixedMeasurementsSet = minMeasurementInput[i] != BodyMeasurement::InvalidValue && maxMeasurementInput[i] != BodyMeasurement::InvalidValue;
5259   Объявляет — bool variableMeasurementsSet = variableMinMeasurementInput[i].first != BodyMeasurement::InvalidValue && variableMinMeasurementInput[i].second != BodyMeasurement::InvalidValue && variableMaxMeasurementInput[i].first != BodyMeasurement::InvalidValue && variableMaxMeasurementInput[i].second != BodyMeasurement::InvalidValue;
5264   Если (!fixedMeasurementsSet && !variableMeasurementsSet)
5266     Вызывает missingIndices.push_back(i)
5268   Иначе
5268     Если (fixedMeasurementsSet && !variableMeasurementsSet)
5270       Записывает в variableMinMeasurementInput[i].first значение minMeasurementInput[i]
5271       Записывает в variableMinMeasurementInput[i].second значение minMeasurementInput[i]
5272       Записывает в variableMaxMeasurementInput[i].first значение maxMeasurementInput[i]
5273       Записывает в variableMaxMeasurementInput[i].second значение maxMeasurementInput[i]
5275     Иначе
5275       Если (!fixedMeasurementsSet && variableMeasurementsSet)
5277         Записывает в minMeasurementInput[i] значение variableMinMeasurementInput[i].first
5278         Записывает в maxMeasurementInput[i] значение variableMaxMeasurementInput[i].second
5282 Если (missingIndices.empty())
5284   Завершает вызов без значения
5287 Объявляет — const auto GetMeasurements = [&](const Eigen::VectorXf& pose) { const DiffData<float> rawControls = poseLogic->EvaluateRawControls(pose); const DiffData<float> joints = poseLogic->EvaluateJoints(0, rawControls); BodyGeometry<float>::State state; rigGeometry->EvaluateBodyGeometry(0, joints, rawControls, state); return BodyMeasurement::GetBodyMeasurements(State.m->Constraints, state.Vertices().Matrix(), rawControls.Value()); };
5296 Объявляет — Eigen::VectorXf minVals = Eigen::VectorXf::Constant(State.m->Constraints.size(), 1000000.0f);
5297 Объявляет — Eigen::VectorXf maxVals = Eigen::VectorXf::Constant(State.m->Constraints.size(), -1000000.0f);
5298 Объявляет — Eigen::VectorXf pose = Eigen::VectorXf::Zero(poseLogic->NumGUIControls());
5299 Объявляет — const float rawControlRange = 5.f;
5301 Цикл — for (size_t i = 0; i < globalIndices.size(); i++)
5303   Вызывает pose.setZero()
5304   Записывает в pose[globalIndices[i]] значение rawControlRange
5305   Объявляет — Eigen::VectorXf measurements = GetMeasurements(pose);
5306   Записывает в minVals значение minVals.cwiseMin(measurements)
5307   Записывает в maxVals значение maxVals.cwiseMax(measurements)
5308   Записывает в pose[globalIndices[i]] значение -rawControlRange
5309   Записывает в measurements значение GetMeasurements(pose)
5310   Записывает в minVals значение minVals.cwiseMin(measurements)
5311   Записывает в maxVals значение maxVals.cwiseMax(measurements)
5314 Перебор — for (int i : missingIndices)
5316   Если (State.m->Constraints[i].GetType() == BodyMeasurement::type_t::Semantic)
5318     Обновляет minVals[i] операцией *= с 1.5f
5319     Обновляет maxVals[i] операцией *= с 1.5f
5321   Записывает в minMeasurementInput[i] значение minVals[i]
5322   Записывает в maxMeasurementInput[i] значение maxVals[i]
5323   Записывает в variableMinMeasurementInput[i] значение {minVals[i], minVals[i]}
5324   Записывает в variableMaxMeasurementInput[i] значение {maxVals[i], maxVals[i]}
```

<a id="sym-497360"></a>

## BodyShapeEditor::Private::SetMinMaxMeasurements::__anon849f52d82502

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5288 · function

```
BodyShapeEditor::Private::SetMinMaxMeasurements::__anon849f52d82502(const Eigen::VectorXf& pose)
```

Лямбда AST · строки 5288–5294

```
5287 Захват лямбды — [&]
5289 Объявляет — const DiffData<float> rawControls = poseLogic->EvaluateRawControls(pose);
5290 Объявляет — const DiffData<float> joints = poseLogic->EvaluateJoints(0, rawControls);
5291 Объявляет — BodyGeometry<float>::State state;
5292 Вызывает rigGeometry->EvaluateBodyGeometry(0, joints, rawControls, state)
5293 Возвращает BodyMeasurement::GetBodyMeasurements(State.m->Constraints, state.Vertices().Matrix(), rawControls.Value())
```

<a id="sym-497361"></a>

## BodyShapeEditor::Private::ScaleMinMaxMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5328 · function

```
void BodyShapeEditor::Private::ScaleMinMaxMeasurements(const State & State)
```

Границы Ctags · строки 5328–5361

```
5330 Объявляет — const float scaleFactor = State.m->ScaleFactor;
5332 Объявляет — std::vector<bool> applyScaleFactorToMeasurementInput;
5333 Вызывает applyScaleFactorToMeasurementInput.reserve(State.m->Constraints.size())
5334 Цикл — for (int i = 0; i < Constraints.size(); i++)
5336   Объявляет — bool shouldApplyScale = Constraints[i].GetType() != BodyMeasurement::Semantic;
5337   Вызывает applyScaleFactorToMeasurementInput.push_back(shouldApplyScale)
5341 Цикл — for (size_t i = 0; i < minMeasurementInput.size(); ++i)
5343   Если (applyScaleFactorToMeasurementInput[i])
5345     Обновляет minMeasurementInput[i] операцией *= с scaleFactor
5346     Обновляет maxMeasurementInput[i] операцией *= с scaleFactor
5351 Цикл — for (size_t i = 0; i < variableMinMeasurementInput.size(); ++i)
5353   Если (applyScaleFactorToMeasurementInput[i])
5355     Обновляет variableMinMeasurementInput[i].first операцией *= с scaleFactor
5356     Обновляет variableMinMeasurementInput[i].second операцией *= с scaleFactor
5357     Обновляет variableMaxMeasurementInput[i].first операцией *= с scaleFactor
5358     Обновляет variableMaxMeasurementInput[i].second операцией *= с scaleFactor
```

<a id="sym-497362"></a>

## BodyShapeEditor::EvaluateConstraintRange

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5363 · function

```
void BodyShapeEditor::EvaluateConstraintRange(const State & State,av::ArrayView<float> MinValues,av::ArrayView<float> MaxValues,bool bScaleWithHeight) const
```

AST · строки 5363–5424

```
5365 Объявляет — const auto& constraints = State.m->Constraints;
5366 Если ((MinValues.size() != MaxValues.size()) || (MinValues.size() != constraints.size()))
5368   Вызывает CARBON_CRITICAL("Output values buffer is not of right size")
5371 Вызывает m->SetMinMaxMeasurements(State)
5372 Вызывает m->ScaleMinMaxMeasurements(State)
5374 Если (bScaleWithHeight)
5376   Если (m->heightConstraintIndex < 0)
5378     Цикл — for (int i = 0; i < constraints.size(); i++)
5380       Объявляет — const BodyMeasurement& constraint = constraints[i];
5381       Если (constraint.GetName() == "Height" || constraint.GetName() == "height")
5383         Записывает в m->heightConstraintIndex значение i
5384         Выходит из ближайшего цикла или switch — break;
5389   Если (m->heightConstraintIndex < 0 || m->heightConstraintIndex >= constraints.size())
5391     Вызывает CARBON_CRITICAL("Constraints must include a valid Height constraint")
5395   Объявляет — const auto& measurements = State.GetNamedConstraintMeasurements();
5397   Объявляет — float height = 177.5f;
5399   Если (!State.GetConstraintTarget(m->heightConstraintIndex, height))
5401     Записывает в height значение measurements[m->heightConstraintIndex]
5404   Объявляет — float min = m->variableMinMeasurementInput[m->heightConstraintIndex].first;
5405   Объявляет — float max = m->variableMaxMeasurementInput[m->heightConstraintIndex].second;
5406   Если (max <= min)
5408     Вызывает CARBON_CRITICAL("Height constraint invalid. Max is less than or equal to Min ")
5410   Объявляет — float heightRatio = (height - min) / (max - min);
5411   Записывает в heightRatio значение std::clamp(heightRatio, 0.f, 1.f)
5413   Цикл — for (int i = 0; i < m->variableMinMeasurementInput.size(); ++i)
5415     Записывает в MinValues[i] значение std::lerp(m->variableMinMeasurementInput[i].first, m->variableMinMeasurementInput[i].second, heightRatio)
5416     Записывает в MaxValues[i] значение std::lerp(m->variableMaxMeasurementInput[i].first, m->variableMaxMeasurementInput[i].second, heightRatio)
5419 Иначе
5421   Вызывает std::copy_n(m->minMeasurementInput.data(), m->minMeasurementInput.size(), MinValues.data())
5422   Вызывает std::copy_n(m->maxMeasurementInput.data(), m->maxMeasurementInput.size(), MaxValues.data())
```

<a id="sym-497363"></a>

## BodyShapeEditor::RestoreState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5426 · function

```
std::shared_ptr<BodyShapeEditor::State> BodyShapeEditor::RestoreState(trio::BoundedIOStream * InputStream)
```

AST · строки 5426–5678

```
5428 Объявляет — auto state = std::shared_ptr<State>(new State());
5429 Записывает в state->m->GuiControls значение Eigen::VectorX<float>::Zero(m->poseLogic->NumGUIControls())
5430 Записывает в state->m->GuiControlsPrior значение Eigen::VectorX<float>::Zero(m->poseLogic->NumGUIControls())
5431 Записывает в state->m->RawControls значение Eigen::VectorX<float>::Zero(m->poseLogic->NumRawControls())
5432 Записывает в state->m->Constraints значение m->Constraints
5433 Записывает в state->m->JointBindMatrices значение m->rigGeometry->GetBindMatrices()
5434 Записывает в state->m->JointDeltas значение Eigen::Matrix<float, 3, -1>::Zero(3, m->rigGeometry->NumJoints())
5435 Объявляет — bool success = true;
5436 Объявляет — MHCBinaryInputArchive archive(InputStream);
5438 Объявляет — int32_t MagicNumber = { -1 };
5439 Объявляет — int32_t Version = { -1 };
5440 Вызывает archive(MagicNumber)
5441 Вызывает archive(Version)
5442 Если (MagicNumber != m->MagicNumber)
5444   Вызывает LOG_ERROR("stream does not contain a MHC body state")
5445   Записывает в success значение false
5447 Если ((Version < 1) || (Version > 15))
5449   Вызывает LOG_ERROR("version {} is not supported", Version)
5450   Записывает в success значение false
5453 Объявляет — SparseMatrix<float> PreviousSkinning;
5454 Если (success)
5456   Если (Version > 3)
5458     Вызывает archive(state->m->ModelVersion)
5460   Иначе
5462     Записывает в state->m->ModelVersion значение "0.4.4"
5464   Вызывает DeserializeEigenMatrix(archive, InputStream, state->m->GuiControls)
5467   Объявляет — const int savedGuiControlCount = static_cast<int>(state->m->GuiControls.size());
5468   Если (state->m->GuiControls.size() != m->poseLogic->NumGUIControls())
5470     Вызывает state->m->GuiControls.setZero(m->poseLogic->NumGUIControls())
5473   Если (Version < 10)
5475     Вызывает ResetPoseGuiControls(*state)
5478   Записывает в state->m->GuiControlsPrior значение state->m->GuiControls
5481   Если (Version > 3)
5483     Объявляет — std::size_t targetMeasurementsSize;
5484     Вызывает archive(targetMeasurementsSize)
5485     Вызывает state->m->TargetMeasurements.reserve(targetMeasurementsSize)
5486     Цикл — for (std::size_t i = 0; i < targetMeasurementsSize; i++)
5488       Объявляет — std::string targetName;
5489       Объявляет — float targetValue;
5491       Вызывает archive(targetName)
5492       Записывает в targetName значение BodyMeasurement::GetAlias(targetName)
5493       Вызывает archive(targetValue)
5494       Объявляет — auto constraintIter = std::find_if(m->Constraints.begin(), m->Constraints.end(), [&targetName](const auto& Constraint) { return Constraint.GetName() == targetName; });
5496       Если (constraintIter != m->Constraints.end())
5498         Вызывает state->m->TargetMeasurements.push_back({ static_cast<int>(std::distance(m->Constraints.begin(), constraintIter)), targetValue })
5502   Иначе
5504     Вызывает archive(state->m->TargetMeasurements)
5506     Если ((m->ModelVersion != "0.4.5") && (m->ModelVersion != "0.4.6"))
5508       Вызывает state->m->TargetMeasurements.clear()
5512   Вызывает DeserializeEigenMatrix(archive, InputStream, state->m->VertexDeltas)
5513   Если (Version > 4)
5515     Вызывает DeserializeEigenMatrix(archive, InputStream, state->m->JointDeltas)
5516     Если (state->m->JointDeltas.cols()==0)
5518       Записывает в state->m->JointDeltas значение Eigen::Matrix<float, 3, -1>::Zero(3, m->rigGeometry->NumJoints())
5520     Если (Version > 5 && Version < 10)
5521       Объявляет — Eigen::VectorXf CustomPose;
5522       Вызывает DeserializeEigenMatrix(archive, InputStream, CustomPose)
5525   Если (Version > 13)
5527     Вызывает DeserializeEigenMatrix(archive, InputStream, state->m->BodySeamDelta)
5530   Объявляет — Eigen::Matrix<float, 3, -1> vertices;
5531   Вызывает DeserializeEigenMatrix(archive, InputStream, vertices)
5532   Объявляет — Eigen::Matrix<float, 3, -1> jointPositions;
5533   Если (Version > 1)
5535     Вызывает DeserializeEigenMatrix(archive, InputStream, jointPositions)
5536     Цикл — for (size_t i = 0; i < std::min<int>((int)state->m->JointBindMatrices.size(), (int)jointPositions.cols()); ++i)
5538       Записывает в state->m->JointBindMatrices[i].translation() значение jointPositions.col(i)
5542   Если (Version > 7 )
5544     Объявляет — Eigen::Matrix<float, 3 ,-1> allLinear;
5545     Вызывает DeserializeEigenMatrix(archive, InputStream, allLinear)
5546     Цикл — for (size_t i = 0; i < std::min<int>((int)state->m->JointBindMatrices.size(), (int)allLinear.cols()); ++i)
5548       Записывает в state->m->JointBindMatrices[i].linear() значение allLinear.block<3,3>(0, i * 3)
5552   Если (Version > 2 && Version < 7)
5554     Объявляет — Eigen::VectorXf translation;
5555     Вызывает DeserializeEigenMatrix(archive, InputStream, translation)
5556     Если (translation.size() >= 3)
5558       Объявляет — const auto& guiControlNames = m->poseLogic->GuiControlNames();
5559       Объявляет — const std::array<std::string, 3> translationControlNames = { "pose_rigid_root.tx", "pose_rigid_root.ty", "pose_rigid_root.tz" };
5560       Цикл — for (int i = 0; i < 3; ++i)
5562         Объявляет — auto it = std::find(guiControlNames.begin(), guiControlNames.end(), translationControlNames[i]);
5563         Если (it != guiControlNames.end())
5565           Записывает в state->m->GuiControls[std::distance(guiControlNames.begin(), it)] значение translation[i]
5571   Если (Version > 4)
5573     Вызывает archive(state->m->VertexDeltaScale)
5574     Вызывает archive(state->m->FloorOffsetApplied)
5583   Объявляет — bool bRefitted = false;
5584   Объявляет — const bool controlLayoutChanged = (savedGuiControlCount != m->poseLogic->NumGUIControls());
5585   Если (state->m->ModelVersion != m->ModelVersion || controlLayoutChanged)
5587     Объявляет — FitToTargetOptions options;
5588     Объявляет — auto previousPCA = state->m->GuiControls;
5591     Объявляет — const auto& guiControlNames = m->poseLogic->GuiControlNames();
5592     Объявляет — std::vector<int> poseIndices;
5593     Цикл — for (int i = 0; i < static_cast<int>(guiControlNames.size()); ++i)
5595       Если (guiControlNames[i].find("pose_driver") == 0 || guiControlNames[i].starts_with("pose_rigid_pelvis"))
5596         Вызывает poseIndices.push_back(i)
5598     Вызывает state->SetLockedControlIndices(poseIndices)
5599     Вызывает SolveForTemplateMesh(*state, vertices, options)
5600     Записывает в bRefitted значение true
5601     Вызывает state->ClearLockedControls()
5609     Вызывает SetNeutralJointsTranslations(*state, jointPositions)
5610     Вызывает SetNeutralMesh(*state, vertices)
5611     Если (m->skinningModels.contains(state->m->ModelVersion))
5613       Записывает в PreviousSkinning значение m->skinningModels[state->m->ModelVersion].calculateResult(previousPCA(m->globalIndices))
5615     Объявляет — const auto& newMesurements = state->GetNamedConstraintMeasurements();
5616     Перебор — for (auto& [k, v] : state->m->TargetMeasurements)
5618       Записывает в v значение newMesurements[k]
5621   Если (Version > 8)
5623     Вызывает archive(state->m->LockedControlIndices)
5626   Если (Version > 10)
5628     Вызывает archive(state->m->faceBlend)
5629     Объявляет — bool hasFaceState = false;
5630     Вызывает archive(hasFaceState)
5631     Если (hasFaceState && m->facePatchBlendModel)
5633       Записывает в state->m->faceState значение m->facePatchBlendModel->CreateState()
5634       Объявляет — Eigen::VectorXf faceStateData;
5635       Вызывает DeserializeEigenMatrix(archive, InputStream, faceStateData)
5636       Вызывает state->m->faceState->DeserializeFromVector(faceStateData)
5638     Иначе
5638       Если (hasFaceState && !m->facePatchBlendModel)
5645         Объявляет — Eigen::VectorXf throwaway;
5646         Вызывает DeserializeEigenMatrix(archive, InputStream, throwaway)
5648       Иначе
5648         Если (m->facePatchBlendModel)
5650           Записывает в state->m->faceState значение m->facePatchBlendModel->CreateState()
5653   Иначе
5653     Если (m->facePatchBlendModel)
5655       Записывает в state->m->faceState значение m->facePatchBlendModel->CreateState()
5658   Объявляет — float scaleFactor = 1.0f;
5659   Если (Version > 11)
5661     Вызывает archive(scaleFactor)
5663   Если (!bRefitted)
5665     Записывает в state->m->ScaleFactor значение scaleFactor
5668   Если (Version > 14)
5670     Вызывает archive(state->m->EvaluatePose)
5674 Вызывает EvaluateState(*state)
5675 Записывает в state->m->CustomSkinning значение PreviousSkinning
5677 Возвращает state
```

<a id="sym-497364"></a>

## BodyShapeEditor::RestoreState::__anon849f52d82602

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5495 · function

```
BodyShapeEditor::RestoreState::__anon849f52d82602(const auto& Constraint)
```

Лямбда AST · строки 5495–5495

```
5494 Захват лямбды — [&targetName]
5495 Возвращает Constraint.GetName() == targetName
```

<a id="sym-497365"></a>

## BodyShapeEditor::DumpState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5680 · function

```
void BodyShapeEditor::DumpState(const State & state,trio::BoundedIOStream * OutputStream)
```

AST · строки 5680–5729

```
5682 Объявляет — MHCBinaryOutputArchive archive { OutputStream };
5684 Объявляет — int32_t Version = 15;
5685 Вызывает archive(m->MagicNumber)
5686 Вызывает archive(Version)
5687 Вызывает archive(m->ModelVersion)
5689 Вызывает SerializeEigenMatrix(archive, OutputStream, state.m->GuiControls)
5692 Вызывает archive(state.m->TargetMeasurements.size())
5693 Перебор — for (const auto& [k, v] : state.m->TargetMeasurements)
5695   Вызывает archive(m->Constraints[k].GetName())
5696   Вызывает archive(v)
5699 Вызывает SerializeEigenMatrix(archive, OutputStream, state.m->VertexDeltas)
5700 Вызывает SerializeEigenMatrix(archive, OutputStream, state.m->JointDeltas)
5701 Вызывает SerializeEigenMatrix(archive, OutputStream, state.m->BodySeamDelta)
5703 Вызывает SerializeEigenMatrix(archive, OutputStream, state.m->RigMeshes[0].Vertices())
5705 Объявляет — Eigen::Matrix<float, 3, -1> jointPositions(3, (int)state.m->JointBindMatrices.size());
5706 Объявляет — Eigen::Matrix<float, 3, -1> allLinear(3, 3 * (int)state.m->JointBindMatrices.size());
5707 Цикл — for (size_t i = 0; i < state.m->JointBindMatrices.size(); ++i)
5709   Записывает в jointPositions.col(i) значение state.m->JointBindMatrices[i].translation()
5710   Записывает в allLinear.block<3,3>(0, i * 3) значение state.m->JointBindMatrices[i].linear()
5712 Вызывает SerializeEigenMatrix(archive, OutputStream, jointPositions)
5713 Вызывает SerializeEigenMatrix(archive, OutputStream, allLinear)
5714 Вызывает archive(state.m->VertexDeltaScale)
5715 Вызывает archive(state.m->FloorOffsetApplied)
5716 Вызывает archive(state.m->LockedControlIndices)
5718 Вызывает archive(state.m->faceBlend)
5719 Объявляет — bool hasFaceState = state.m->faceState.has_value();
5720 Вызывает archive(hasFaceState)
5721 Если (hasFaceState)
5723   Объявляет — Eigen::VectorXf faceStateData = state.m->faceState->SerializeToVector();
5724   Вызывает SerializeEigenMatrix(archive, OutputStream, faceStateData)
5727 Вызывает archive(state.m->ScaleFactor)
5728 Вызывает archive(state.m->EvaluatePose)
```

<a id="sym-497366"></a>

## EvaluateLength

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5732 · function

```
std::pair<T,Eigen::RowVectorX<T>> EvaluateLength(const Eigen::Matrix<T,3,-1> & vertices,const Eigen::SparseMatrix<T,Eigen::RowMajor> & evaluationMatrix,const std::vector<BarycentricCoordinates<T>> & lines)
```

AST · строки 5732–5762

```
5736 Объявляет — T length = 0;
5737 Объявляет — Eigen::RowVectorX<T> jacobian = Eigen::RowVectorX<T>::Zero(evaluationMatrix.cols());
5739 Цикл — for (int j = 0; j < (int)lines.size() - 1; j++)
5741   Объявляет — const BarycentricCoordinates<float>& b0 = lines[j];
5742   Объявляет — const BarycentricCoordinates<float>& b1 = lines[j + 1];
5743   Объявляет — const Eigen::Vector3<T> segment = b1.template Evaluate<3>(vertices) - b0.template Evaluate<3>(vertices);
5744   Объявляет — const T segmentLength = segment.norm();
5745   Объявляет — const T segmentWeight = segmentLength > T(1e-9f) ? T(1) / segmentLength : T(0);
5746   Обновляет length операцией += с segmentLength
5748   Цикл — for (int d = 0; d < 3; d++)
5750     Объявляет — T b0w = (T)b0.Weight(d);
5751     Объявляет — T b1w = (T)b1.Weight(d);
5752     Обновляет jacobian операцией += с (-segmentWeight * segment[0] * b0w) * evaluationMatrix.row(3 * b0.Index(d) + 0)
5753     Обновляет jacobian операцией += с (-segmentWeight * segment[1] * b0w) * evaluationMatrix.row(3 * b0.Index(d) + 1)
5754     Обновляет jacobian операцией += с (-segmentWeight * segment[2] * b0w) * evaluationMatrix.row(3 * b0.Index(d) + 2)
5755     Обновляет jacobian операцией += с (segmentWeight * segment[0] * b1w) * evaluationMatrix.row(3 * b1.Index(d) + 0)
5756     Обновляет jacobian операцией += с (segmentWeight * segment[1] * b1w) * evaluationMatrix.row(3 * b1.Index(d) + 1)
5757     Обновляет jacobian операцией += с (segmentWeight * segment[2] * b1w) * evaluationMatrix.row(3 * b1.Index(d) + 2)
5761 Возвращает { length, jacobian }
```

<a id="sym-497367"></a>

## EvaluateDistance

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5765 · function

```
std::pair<T,Eigen::RowVectorX<T>> EvaluateDistance(const Eigen::Matrix<T,3,-1> & vertices,const Eigen::SparseMatrix<T,Eigen::RowMajor> & evaluationMatrix,int vID1,int vID2)
```

AST · строки 5765–5772

```
5770 Объявляет — Eigen::RowVectorX<T> jacobian = evaluationMatrix.row(3 * vID2 + 1) - evaluationMatrix.row(3 * vID1 + 1);
5771 Возвращает { vertices(1, vID2) - vertices(1, vID1), jacobian }
```

<a id="sym-497368"></a>

## EvaluateSemantic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5775 · function

```
std::pair<T,Eigen::RowVectorX<T>> EvaluateSemantic(const Eigen::VectorX<T> & rawControls,const Eigen::VectorX<T> & weights)
```

AST · строки 5775–5779

```
5777 Объявляет — Eigen::RowVectorX<T> jacobian = weights.transpose();
5778 Возвращает { rawControls.head(weights.size()).dot(weights), jacobian }
```

<a id="sym-497369"></a>

## GetUsedVertexIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5781 · function

```
std::vector<int> GetUsedVertexIndices(int numVertices,const std::vector<BodyMeasurement> & measurements)
```

AST · строки 5781–5809

```
5783 Объявляет — std::vector<int> indices;
5784 Вызывает indices.reserve(numVertices)
5786 Объявляет — std::vector<bool> used(numVertices, false);
5787 Цикл — for (size_t i = 0; i < measurements.size(); i++)
5789   Перебор — for (const auto& b : measurements[i].GetBarycentricCoordinates())
5791     Записывает в used[b.Index(0)] значение true
5792     Записывает в used[b.Index(1)] значение true
5793     Записывает в used[b.Index(2)] значение true
5795   Цикл — for (size_t j = 0; j < measurements[i].GetVertexIDs().size(); ++j)
5797     Записывает в used[measurements[i].GetVertexIDs()[j]] значение true
5800 Цикл — for (int vID = 0; vID < (int)used.size(); ++vID)
5802   Если (used[vID])
5804     Вызывает indices.push_back(vID)
5808 Возвращает indices
```

<a id="sym-497370"></a>

## BodyShapeEditor::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5811 · function

```
void BodyShapeEditor::Solve(State & State,float priorWeight,const int) const
```

AST · строки 5811–5987

```
5813 Объявляет — const int numVertices = m->rigGeometry->GetMesh(0).NumVertices();
5815 Объявляет — const std::vector<int> indices = GetUsedVertexIndices(numVertices, State.m->Constraints);
5817 Объявляет — Eigen::VectorXf symControls = m->symControls->GuiToSymmetricControls(State.m->GuiControls);
5818 Объявляет — const auto& symToGuiMat = m->symControls->SymmetricToGuiControlsMatrix();
5819 Объявляет — const auto& guiToRawMat = m->guiToRawMappingMatrix;
5820 Объявляет — Eigen::SparseMatrix<float, Eigen::RowMajor> symToRawMat = guiToRawMat * symToGuiMat;
5821 Объявляет — const Eigen::SparseMatrix<float, Eigen::RowMajor>& symEvalMat = m->symmetricIdentityVertexEvaluationMatrix;
5822 Объявляет — Eigen::Matrix<float, 3, -1> currVertices = m->rigGeometry->GetMesh(0).Vertices();
5824 Объявляет — Eigen::MatrixXf AtA(symControls.size(), symControls.size());
5825 Объявляет — Eigen::VectorXf Atb(symControls.size());
5827 Объявляет — const int numIterationsSteps = 2;
5828 Объявляет — std::set<std::string> involvedConstraintNames = {};
5829 Перебор — for (const auto& [constraintNames, affectedRegions] : m->solveSteps)
5831   Вызывает involvedConstraintNames.insert(constraintNames.begin(), constraintNames.end())
5832   Объявляет — std::vector<bool> usedSymmetricControls(symControls.size(), false);
5833   Объявляет — int affected = 0;
5834   Перебор — for (const std::string& regionName : affectedRegions)
5836     Объявляет — bool found = false;
5837     Объявляет — auto it = m->shapePcaControls.find(regionName);
5838     Если (it != m->shapePcaControls.end())
5840       Записывает в found значение true
5841       Перебор — for (int rawControl : it->second)
5843         Объявляет — int guiControl = m->rawToGuiControls[rawControl];
5844         Цикл — for (Eigen::SparseMatrix<float, Eigen::RowMajor>::InnerIterator itMat(symToGuiMat, guiControl); itMat; ++itMat)
5846           Записывает в usedSymmetricControls[itMat.col()] значение true
5847           Операция — affected++
5851     Записывает в it значение m->skeletonPcaControls.find(regionName)
5852     Если (it != m->skeletonPcaControls.end())
5854       Записывает в found значение true
5855       Перебор — for (int rawControl : it->second)
5857         Объявляет — int guiControl = m->rawToGuiControls[rawControl];
5858         Цикл — for (Eigen::SparseMatrix<float, Eigen::RowMajor>::InnerIterator itMat(symToGuiMat, guiControl); itMat; ++itMat)
5860           Записывает в usedSymmetricControls[itMat.col()] значение true
5861           Операция — affected++
5865     Если (!found)
5867       Цикл — for (int guiControl = 0; guiControl < symToGuiMat.outerSize(); ++guiControl)
5869         Цикл — for (Eigen::SparseMatrix<float, Eigen::RowMajor>::InnerIterator itMat(symToGuiMat, guiControl); itMat; ++itMat)
5871           Записывает в usedSymmetricControls[itMat.col()] значение true
5872           Операция — affected++
5878   Цикл — for (int iter = 0; iter < numIterationsSteps; ++iter)
5880     Объявляет — Eigen::VectorXf guiControls = symToGuiMat * symControls;
5881     Объявляет — Eigen::VectorXf rawControls = guiToRawMat * guiControls;
5883     Вызывает AtA.setZero()
5884     Вызывает Atb.setZero()
5887     Если (priorWeight > 0)
5889       Если (State.m->GuiControlsPrior.size() != guiControls.size())
5891         Записывает в State.m->GuiControlsPrior значение Eigen::VectorXf::Zero(guiControls.size())
5893       Объявляет — Eigen::SparseMatrix<float, Eigen::RowMajor> gwmFullMat = m->gwm * symToGuiMat;
5894       Обновляет AtA операцией += с priorWeight * (gwmFullMat.transpose() * gwmFullMat)
5895       Обновляет Atb операцией += с priorWeight * (gwmFullMat.transpose() * m->gwm * (State.m->GuiControlsPrior - symToGuiMat * symControls))
5898     Перебор — for (int vID : indices)
5900       Записывает в currVertices(0, vID) значение m->rigGeometry->GetMesh(0).Vertices()(0, vID) + symEvalMat.row(3 * vID + 0) * symControls
5901       Записывает в currVertices(1, vID) значение m->rigGeometry->GetMesh(0).Vertices()(1, vID) + symEvalMat.row(3 * vID + 1) * symControls
5902       Записывает в currVertices(2, vID) значение m->rigGeometry->GetMesh(0).Vertices()(2, vID) + symEvalMat.row(3 * vID + 2) * symControls
5905     Перебор — for (const auto& keyValuePair : State.m->TargetMeasurements)
5907       Объявляет — int ConstraintIndex = keyValuePair.first;
5908       Объявляет — float ConstraintWeight = keyValuePair.second;
5909       Если (involvedConstraintNames.count(State.m->Constraints[ConstraintIndex].GetName()) > 0)
5911         Если (State.m->Constraints[ConstraintIndex].GetType() == BodyMeasurement::Axis)
5914           Объявляет — auto [dist, jacobian] = EvaluateDistance<float>(currVertices, symEvalMat, State.m->Constraints[ConstraintIndex].GetVertexIDs()[0], State.m->Constraints[ConstraintIndex].GetVertexIDs()[1]);
5918           Обновляет AtA.template triangularView<Eigen::Lower>() операцией += с jacobian.transpose() * jacobian
5919           Обновляет Atb операцией += с jacobian.transpose() * (ConstraintWeight - dist)
5921         Иначе
5921           Если (State.m->Constraints[ConstraintIndex].GetType() == BodyMeasurement::Semantic)
5924             Объявляет — const int numLocalControls = static_cast<int>(m->rawLocalIndices.size());
5925             Объявляет — auto [value, jacobian] = EvaluateSemantic<float>(rawControls, State.m->Constraints[ConstraintIndex].GetWeights());
5926             Объявляет — Eigen::RowVectorXf symJacobian = jacobian * symToRawMat.topRows(numLocalControls);
5927             Объявляет — float diff = ConstraintWeight - value;
5928             Обновляет AtA.template triangularView<Eigen::Lower>() операцией += с State.m->SemanticWeight * (symJacobian.transpose() * symJacobian)
5929             Обновляет Atb операцией += с State.m->SemanticWeight * (symJacobian.transpose() * diff)
5931           Иначе
5934             Объявляет — auto [value, jacobian] = EvaluateLength(currVertices, symEvalMat, State.m->Constraints[ConstraintIndex].GetBarycentricCoordinates());
5935             Объявляет — float diff = ConstraintWeight - value;
5936             Обновляет AtA.template triangularView<Eigen::Lower>() операцией += с (jacobian.transpose() * jacobian)
5937             Обновляет Atb операцией += с (jacobian.transpose() * diff)
5942     Цикл — for (int i = 0; i < (int)usedSymmetricControls.size(); ++i)
5944       Если (!usedSymmetricControls[i])
5946         Вызывает AtA.col(i).setZero()
5947         Вызывает AtA.row(i).setZero()
5948         Вложенное определение — Atb(i) = 0;
5953     Цикл — for (int i = 0; i < AtA.cols(); ++i)
5955       Обновляет AtA(i, i) операцией += с 1e-2f
5959     Объявляет — const Eigen::VectorXf dx = AtA.template selfadjointView<Eigen::Lower>().llt().solve(Atb);
5960     Обновляет symControls операцией += с dx
5964 Записывает в State.m->GuiControls значение symToGuiMat * symControls
5965 Записывает в State.m->RawControls значение m->poseLogic->EvaluateRawControls(DiffData<float>(State.m->GuiControls)).Value()
5966 Объявляет — const auto& rawControls = State.m->RawControls;
5967 Объявляет — const float rawMean = rawControls.mean();
5968 Объявляет — const float rawStdDev = std::sqrt((rawControls.array() - rawMean).square().sum() / rawControls.size());
5969 Цикл — for (int i = 0; i < State.m->RawControls.size(); ++i)
5971   Объявляет — const auto& rawControlName = m->poseLogic->RawControlNames()[i];
5972   Если (rawControlName.starts_with("local_groin") || rawControlName.starts_with("local_pelvis_0"))
5974     Объявляет — auto& groinControl = State.m->RawControls[i];
5975     Если (groinControl < rawMean - 2 * rawStdDev)
5977       Записывает в groinControl значение rawMean - 2 * rawStdDev
5979     Иначе
5979       Если (groinControl > rawMean + 2 * rawStdDev)
5981         Записывает в groinControl значение rawMean + 2 * rawStdDev
5985 Вызывает UpdateGuiFromRawControls(State)
5986 Вызывает EvaluateState(State)
```

<a id="sym-497371"></a>

## BodyShapeEditor::ComputePosedRBFJointGroups

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 5989 · function

```
void BodyShapeEditor::ComputePosedRBFJointGroups(const State & State,dna::Writer * InOutDnaWriter) const
```

AST · строки 5989–6111

```
5991 Объявляет — constexpr float rad2deg = float(180.0 / CARBON_PI);
5992 Объявляет — const uint16_t numJoints = m->rigGeometry->NumJoints();
5993 Объявляет — constexpr int dofPerJoint = 9;
5994 Объявляет — const int numJointDOFs = numJoints * dofPerJoint;
5995 Объявляет — const auto& jointHierarchy = m->rigGeometry->GetJointParentIndices();
5998 Объявляет — const DiffData<float> baseJoints = m->poseLogic->EvaluateJoints(0, State.m->RawControls);
5999 Объявляет — const DiffData<float> rbfControlsAtPose = m->rbfLogic->EvaluatePoseControlsFromJoints(baseJoints, true);
6000 Объявляет — const Eigen::VectorXf c0 = rbfControlsAtPose.Value();
6001 Объявляет — const int numRBFControls = static_cast<int>(c0.size());
6004 Объявляет — const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& W0 = State.GetWorldMatrices();
6008 Объявляет — auto extractLocalDeltaDOFs = [&](const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& W) -> Eigen::VectorXf { Eigen::VectorXf dofs = Eigen::VectorXf::Zero(numJointDOFs); for (uint16_t ji = 0; ji < numJoints; ++ji) { // compute local transforms for both reference and perturbed Eigen::Transform<float, 3, Eigen::Affine> localRef, localPerturbed; const int parentIndex = jointHierarchy[ji]; if (parentIndex >= 0) { localRef = W0[parentIndex].inverse() * W0[ji]; localPerturbed = W[parentIndex].inverse() * W[ji]; } else { localRef = W0[ji]; localPerturbed = W[ji]; } // translation delta Eigen::Vector3f dt = localPerturbed.translation() - localRef.translation(); dofs[ji * dofPerJoint + 0] = dt.x(); dofs[ji * dofPerJoint + 1] = dt.y(); dofs[ji * dofPerJoint + 2] = dt.z(); // rotation delta: extract relative rotation localRef^-1 * localPerturbed Eigen::Matrix3f deltaR = localRef.linear().transpose() * localPerturbed.linear(); Eigen::Vector3f deltaEuler = RotationMatrixToEulerXYZ<float>(deltaR); dofs[ji * dofPerJoint + 3] = deltaEuler.x(); dofs[ji * dofPerJoint + 4] = deltaEuler.y(); dofs[ji * dofPerJoint + 5] = deltaEuler.z(); // scale delta (typically zero for body, but compute for completeness) // extract scale from linear part: scale = column norms of rotation-free part // for small perturbations, approximate as identity dofs[ji * dofPerJoint + 6] = 0.0f; dofs[ji * dofPerJoint + 7] = 0.0f; dofs[ji * dofPerJoint + 8] = 0.0f; } return dofs; };
6051 Объявляет — Eigen::MatrixXf jacobian = Eigen::MatrixXf::Zero(numJointDOFs, numRBFControls);
6053 Объявляет — constexpr float epsilon = 0.01f;
6055 Цикл — for (int k = 0; k < numRBFControls; ++k)
6058   Объявляет — Eigen::VectorXf cPlus = c0;
6059   Обновляет cPlus[k] операцией += с epsilon
6060   Объявляет — const DiffData<float> rbfJointsPlus = m->poseLogic->EvaluateRbfJoints(0, DiffData<float>(cPlus));
6061   Объявляет — const DiffData<float> twistedJointsPlus = m->twistSwingLogic->EvaluateJointsFromJoints(baseJoints + rbfJointsPlus);
6062   Объявляет — BodyGeometry<float>::State geoStatePlus;
6063   Вызывает m->rigGeometry->EvaluateBodyGeometry(0, twistedJointsPlus, State.m->RawControls, geoStatePlus)
6064   Объявляет — const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& WPlus = geoStatePlus.GetWorldMatrices();
6067   Объявляет — Eigen::VectorXf cMinus = c0;
6068   Обновляет cMinus[k] операцией -= с epsilon
6069   Объявляет — const DiffData<float> rbfJointsMinus = m->poseLogic->EvaluateRbfJoints(0, DiffData<float>(cMinus));
6070   Объявляет — const DiffData<float> twistedJointsMinus = m->twistSwingLogic->EvaluateJointsFromJoints(baseJoints + rbfJointsMinus);
6071   Объявляет — BodyGeometry<float>::State geoStateMinus;
6072   Вызывает m->rigGeometry->EvaluateBodyGeometry(0, twistedJointsMinus, State.m->RawControls, geoStateMinus)
6073   Объявляет — const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& WMinus = geoStateMinus.GetWorldMatrices();
6076   Объявляет — Eigen::VectorXf dofsPlus = extractLocalDeltaDOFs(WPlus);
6077   Объявляет — Eigen::VectorXf dofsMinus = extractLocalDeltaDOFs(WMinus);
6078   Записывает в jacobian.col(k) значение (dofsPlus - dofsMinus) / (2.0f * epsilon)
6082 Цикл — for (std::uint16_t jg = 0; jg < m->jointGroupInputIndices.size(); ++jg)
6084   Вызывает CARBON_ASSERT(jg < m->jointGroupOutputIndices.size())
6085   Вызывает CARBON_ASSERT(jg < m->jointGroupLODs.size())
6086   Объявляет — const auto& inputIndices = m->jointGroupInputIndices[jg];
6087   Объявляет — const auto& outputIndices = m->jointGroupOutputIndices[jg];
6088   Объявляет — const auto& lods = m->jointGroupLODs[jg];
6089   Объявляет — std::vector<float> values;
6090   Вызывает values.reserve(inputIndices.size() * outputIndices.size())
6091   Перебор — for (const auto oi : outputIndices)
6093     Объявляет — float multiplier = 1.0f;
6094     Если (oi % 9 > 2 && oi % 9 < 6)
6096       Записывает в multiplier значение rad2deg
6098     Перебор — for (const auto ii : inputIndices)
6101       Объявляет — const int rbfControlIndex = ii - m->rbfControlOffset;
6102       Объявляет — const float jacobianValue = (rbfControlIndex >= 0 && rbfControlIndex < numRBFControls) ? jacobian(oi, rbfControlIndex) : 0.0f;
6103       Вызывает values.push_back(jacobianValue * multiplier)
6106   Вызывает InOutDnaWriter->setJointGroupValues(jg, values.data(), static_cast<std::uint32_t>(values.size()))
6107   Вызывает InOutDnaWriter->setJointGroupInputIndices(jg, inputIndices.data(), static_cast<std::uint16_t>(inputIndices.size()))
6108   Вызывает InOutDnaWriter->setJointGroupOutputIndices(jg, outputIndices.data(), static_cast<std::uint16_t>(outputIndices.size()))
6109   Вызывает InOutDnaWriter->setJointGroupLODs(jg, lods.data(), static_cast<std::uint16_t>(lods.size()))
```

<a id="sym-497372"></a>

## BodyShapeEditor::ComputePosedRBFJointGroups::__anon849f52d82702

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6009 · function

```
Eigen::VectorXf BodyShapeEditor::ComputePosedRBFJointGroups::__anon849f52d82702(const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& W)
```

Лямбда AST · строки 6009–6048

```
6008 Захват лямбды — [&]
6010 Объявляет — Eigen::VectorXf dofs = Eigen::VectorXf::Zero(numJointDOFs);
6011 Цикл — for (uint16_t ji = 0; ji < numJoints; ++ji)
6014   Объявляет — Eigen::Transform<float, 3, Eigen::Affine> localRef, localPerturbed;
6015   Объявляет — const int parentIndex = jointHierarchy[ji];
6016   Если (parentIndex >= 0)
6018     Записывает в localRef значение W0[parentIndex].inverse() * W0[ji]
6019     Записывает в localPerturbed значение W[parentIndex].inverse() * W[ji]
6021   Иначе
6023     Записывает в localRef значение W0[ji]
6024     Записывает в localPerturbed значение W[ji]
6028   Объявляет — Eigen::Vector3f dt = localPerturbed.translation() - localRef.translation();
6029   Записывает в dofs[ji * dofPerJoint + 0] значение dt.x()
6030   Записывает в dofs[ji * dofPerJoint + 1] значение dt.y()
6031   Записывает в dofs[ji * dofPerJoint + 2] значение dt.z()
6034   Объявляет — Eigen::Matrix3f deltaR = localRef.linear().transpose() * localPerturbed.linear();
6035   Объявляет — Eigen::Vector3f deltaEuler = RotationMatrixToEulerXYZ<float>(deltaR);
6036   Записывает в dofs[ji * dofPerJoint + 3] значение deltaEuler.x()
6037   Записывает в dofs[ji * dofPerJoint + 4] значение deltaEuler.y()
6038   Записывает в dofs[ji * dofPerJoint + 5] значение deltaEuler.z()
6043   Записывает в dofs[ji * dofPerJoint + 6] значение 0.0f
6044   Записывает в dofs[ji * dofPerJoint + 7] значение 0.0f
6045   Записывает в dofs[ji * dofPerJoint + 8] значение 0.0f
6047 Возвращает dofs
```

<a id="sym-497373"></a>

## BodyShapeEditor::StateToDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6113 · function

```
void BodyShapeEditor::StateToDna(const State & State,dna::Writer * InOutDnaWriter,bool combinedBodyAndFace,bool usePosedJoints) const
```

AST · строки 6113–6280

```
6115 Объявляет — std::vector<SparseMatrix<float>> vertexInfluenceWeights;
6116 Вызывает GetVertexInfluenceWeights(State, vertexInfluenceWeights)
6117 Если (vertexInfluenceWeights.size() > 0)
6120   Цикл — for (int lod = 0; lod < NumLODs(); ++lod)
6122     Вызывает InOutDnaWriter->clearSkinWeights((uint16_t)lod)
6123     Объявляет — int numVertices = static_cast<int>(vertexInfluenceWeights[size_t(lod)].rows());
6124     Если (combinedBodyAndFace)
6127       Цикл — for (int vID = numVertices - 1; vID >= 0; --vID)
6129         Объявляет — std::vector<float> weights;
6130         Объявляет — std::vector<uint16_t> indices;
6131         Цикл — for (typename SparseMatrix<float>::InnerIterator it(vertexInfluenceWeights[size_t(lod)], vID); it; ++it)
6133           Если (it.value() != float(0))
6135             Вызывает weights.push_back(it.value())
6136             Вызывает indices.emplace_back((uint16_t)it.col())
6140         Вызывает InOutDnaWriter->setSkinWeightsValues(lod, vID, weights.data(), (uint16_t)weights.size())
6141         Вызывает InOutDnaWriter->setSkinWeightsJointIndices(lod, vID, indices.data(), (uint16_t)indices.size())
6144     Иначе
6147       Цикл — for (int vID = numVertices - 1; vID >= 0; --vID)
6149         Если (m->combinedToBodyMapping[lod].find(vID) != m->combinedToBodyMapping[lod].end())
6151           Объявляет — int bodyVID = m->combinedToBodyMapping[lod][vID];
6152           Объявляет — std::vector<float> weights;
6153           Объявляет — std::vector<uint16_t> indices;
6155           Цикл — for (typename SparseMatrix<float>::InnerIterator it(vertexInfluenceWeights[size_t(lod)], vID); it; ++it)
6157             Если (it.value() != float(0))
6159               Вызывает weights.push_back(it.value())
6160               Вызывает indices.emplace_back((uint16_t)it.col())
6164           Вызывает InOutDnaWriter->setSkinWeightsValues(lod, bodyVID, weights.data(), (uint16_t)weights.size())
6165           Вызывает InOutDnaWriter->setSkinWeightsJointIndices(lod, bodyVID, indices.data(), (uint16_t)indices.size())
6173 Цикл — for (int lod = 0; lod < NumLODs(); ++lod)
6175   Объявляет — const uint16_t meshIndex = static_cast<uint16_t>(lod);
6176   Если (combinedBodyAndFace)
6178     Объявляет — const Eigen::Matrix3Xf& bodyVertices = State.GetMesh(lod).Vertices();
6179     Объявляет — const Eigen::Matrix3Xf& bodyNormals = State.GetMesh(lod).VertexNormals();
6180     Вызывает InOutDnaWriter->setVertexPositions(meshIndex, (const dna::Position*)bodyVertices.data(), uint32_t(bodyVertices.cols()))
6181     Вызывает InOutDnaWriter->setVertexNormals(meshIndex, (const dna::Position*)bodyNormals.data(), uint32_t(bodyNormals.cols()))
6183   Иначе
6185     Объявляет — const std::vector<int>& bodyToCombinedMapping = GetBodyToCombinedMapping(static_cast<int>(lod));
6186     Объявляет — const Eigen::Matrix3Xf bodyVertices = State.GetMesh(lod).Vertices()(Eigen::all, bodyToCombinedMapping);
6187     Объявляет — const Eigen::Matrix3Xf bodyNormals = State.GetMesh(lod).VertexNormals()(Eigen::all, bodyToCombinedMapping);
6188     Вызывает InOutDnaWriter->setVertexPositions(meshIndex, (const dna::Position*)bodyVertices.data(), uint32_t(bodyVertices.cols()))
6189     Вызывает InOutDnaWriter->setVertexNormals(meshIndex, (const dna::Position*)bodyNormals.data(), uint32_t(bodyNormals.cols()))
6194 Объявляет — constexpr float rad2deg = float(180.0 / CARBON_PI);
6196 Объявляет — uint16_t numJoints = m->rigGeometry->NumJoints();
6198 Объявляет — Eigen::Matrix<float, 3, -1> jointTranslations(3, numJoints);
6199 Объявляет — Eigen::Matrix<float, 3, -1> jointRotations(3, numJoints);
6201 Объявляет — const auto& jointHierarchy = m->rigGeometry->GetJointParentIndices();
6203 Объявляет — const auto getJointParent = [&jointHierarchy](std::uint16_t jointIndex) { return jointHierarchy[jointIndex]; };
6208 Объявляет — const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& jointMatrices = usePosedJoints ? State.GetWorldMatrices() : State.GetJointBindMatrices();
6210 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
6212   Объявляет — Eigen::Transform<float, 3, Eigen::Affine> localTransform;
6213   Объявляет — const int parentJointIndex = getJointParent(jointIndex);
6214   Если (parentJointIndex >= 0)
6216     Объявляет — auto parentTransform = jointMatrices[parentJointIndex];
6217     Записывает в localTransform значение parentTransform.inverse() * jointMatrices[jointIndex]
6219   Иначе
6221     Записывает в localTransform значение jointMatrices[jointIndex]
6224   Записывает в jointTranslations.col(jointIndex) значение localTransform.translation()
6225   Записывает в jointRotations.col(jointIndex) значение rad2deg * RotationMatrixToEulerXYZ<float>(localTransform.linear())
6228 Вызывает InOutDnaWriter->setNeutralJointTranslations((dna::Vector3*)jointTranslations.data(), numJoints)
6229 Вызывает InOutDnaWriter->setNeutralJointRotations((dna::Vector3*)jointRotations.data(), numJoints)
6231 Если (m->rbfPCA.mods.size() > 0)
6233   Если (usePosedJoints)
6235     Вызывает ComputePosedRBFJointGroups(State, InOutDnaWriter)
6237   Иначе
6239     Объявляет — auto rbfMatrix = m->rbfPCA.calculateResult(State.m->GuiControls(m->globalIndices));
6240     Объявляет — const float uniformScale = (State.m->ScaleFactor != 0.0f) ? State.m->ScaleFactor : 1.0f;
6241     Цикл — for (std::uint16_t jg = 0; jg < m->jointGroupInputIndices.size(); ++jg)
6243       Вызывает assert(jg < m->jointGroupOutputIndices.size())
6244       Вызывает assert(jg < m->jointGroupLODs.size())
6245       Объявляет — const auto& inputIndices = m->jointGroupInputIndices[jg];
6246       Объявляет — const auto& outputIndices = m->jointGroupOutputIndices[jg];
6247       Объявляет — const auto& lods = m->jointGroupLODs[jg];
6248       Объявляет — std::vector<float> values;
6249       Вызывает values.reserve(inputIndices.size() * outputIndices.size())
6250       Перебор — for (const auto oi : outputIndices)
6252         Объявляет — const int dof = oi % 9;
6253         Объявляет — float multiplier = 1.0f;
6254         Если (dof < 3)
6262           Записывает в multiplier значение uniformScale
6264         Иначе
6264           Если (dof < 6)
6266             Записывает в multiplier значение rad2deg
6268         Перебор — for (const auto ii : inputIndices)
6270           Вызывает values.push_back(rbfMatrix.coeff(oi, ii - m->rbfControlOffset) * multiplier)
6273       Вызывает InOutDnaWriter->setJointGroupValues(jg, values.data(), static_cast<std::uint32_t>(values.size()))
6274       Вызывает InOutDnaWriter->setJointGroupInputIndices(jg, inputIndices.data(), static_cast<std::uint16_t>(inputIndices.size()))
6275       Вызывает InOutDnaWriter->setJointGroupOutputIndices(jg, outputIndices.data(), static_cast<std::uint16_t>(outputIndices.size()))
6276       Вызывает InOutDnaWriter->setJointGroupLODs(jg, lods.data(), static_cast<std::uint16_t>(lods.size()))
```

<a id="sym-497374"></a>

## BodyShapeEditor::StateToDna::__anon849f52d82802

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6204 · function

```
BodyShapeEditor::StateToDna::__anon849f52d82802(std::uint16_t jointIndex)
```

Лямбда AST · строки 6204–6206

```
6203 Захват лямбды — [&jointHierarchy]
6205 Возвращает jointHierarchy[jointIndex]
```

<a id="sym-497375"></a>

## BodyShapeEditor::NumJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6282 · function

```
int BodyShapeEditor::NumJoints() const
```

Возвращает результат m->rigGeometry->NumJoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6282–6285

```
6284 Возвращает m->rigGeometry->NumJoints()
```

<a id="sym-497376"></a>

## BodyShapeEditor::GetJointNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6287 · function

```
const std::vector<std::string> & BodyShapeEditor::GetJointNames() const
```

Возвращает результат m->rigGeometry->GetJointNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6287–6290

```
6289 Возвращает m->rigGeometry->GetJointNames()
```

<a id="sym-497377"></a>

## BodyShapeEditor::GetJointParentIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6292 · function

```
const std::vector<int> & BodyShapeEditor::GetJointParentIndices() const
```

Возвращает результат m->rigGeometry->GetJointParentIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6292–6295

```
6294 Возвращает m->rigGeometry->GetJointParentIndices()
```

<a id="sym-497378"></a>

## BodyShapeEditor::GetNeutralJointTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6297 · function

```
void BodyShapeEditor::GetNeutralJointTransform(const State & State,std::uint16_t JointIndex,Eigen::Vector3f & OutJointTranslation,Eigen::Vector3f & OutJointRotation) const
```

AST · строки 6297–6303

```
6302 Вызывает GetNeutralJointTransform(State.GetJointBindMatrices(), JointIndex, OutJointTranslation, OutJointRotation)
```

<a id="sym-497379"></a>

## BodyShapeEditor::GetNeutralJointTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6305 · function

```
void BodyShapeEditor::GetNeutralJointTransform(const std::vector<Eigen::Transform<float,3,Eigen::Affine>> & BindPoseMatrices,std::uint16_t JointIndex,Eigen::Vector3f & OutJointTranslation,Eigen::Vector3f & OutJointRotation) const
```

AST · строки 6305–6334

```
6307 Если (JointIndex >= m->rigGeometry->NumJoints())
6309   Вызывает CARBON_CRITICAL("JointIndex out of range")
6312 Если (BindPoseMatrices.size() < m->rigGeometry->NumJoints())
6314   Вызывает CARBON_CRITICAL("Invalid number of BindPoseMatrices")
6317 Объявляет — const auto& jointHierarchy = m->rigGeometry->GetJointParentIndices();
6319 Объявляет — Eigen::Transform<float, 3, Eigen::Affine> localTransform;
6320 Объявляет — const int parentJointIndex = jointHierarchy[JointIndex];
6321 Если (parentJointIndex >= 0)
6323   Объявляет — auto parentTransform = BindPoseMatrices[parentJointIndex];
6324   Записывает в localTransform значение parentTransform.inverse() * BindPoseMatrices[JointIndex]
6326 Иначе
6328   Записывает в localTransform значение BindPoseMatrices[JointIndex]
6331 Записывает в OutJointTranslation значение localTransform.translation()
6332 Объявляет — constexpr float rad2deg = float(180.0 / CARBON_PI);
6333 Записывает в OutJointRotation значение rad2deg * RotationMatrixToEulerXYZ<float>(localTransform.linear())
```

<a id="sym-497380"></a>

## ScatterCol

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6336 · function

```
Eigen::Matrix<float,3,-1> ScatterCol(const Eigen::Matrix<float,3,-1> & input,const std::vector<int> & ids,int numCols)
```

AST · строки 6336–6344

```
6338 Объявляет — Eigen::Matrix<float, 3, -1> target = Eigen::Matrix<float, 3, -1>::Zero(3, numCols);
6339 Цикл — for (int i = 0; i < (int)ids.size(); ++i)
6341   Записывает в target.col(ids[i]) значение input.col(i)
6343 Возвращает target
```

<a id="sym-497381"></a>

## BodyShapeEditor::SetCustomGeometryToState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6347 · function

```
void BodyShapeEditor::SetCustomGeometryToState(State & State,std::shared_ptr<const BodyGeometry<float>> Geometry,bool Fit)
```

AST · строки 6347–6381

```
6349 Если (!Geometry)
6351   Завершает вызов без значения
6354 Если (Fit)
6356   Объявляет — FitToTargetOptions fitToTargetOptions;
6358   Объявляет — const int numVertices = Geometry->GetMesh(0).NumVertices();
6359   Объявляет — std::vector<int> mapping(numVertices);
6360   Вызывает std::iota(mapping.begin(), mapping.end(), 0)
6361   Объявляет — Eigen::Matrix3Xf InJoints = Eigen::Matrix3Xf::Zero(3, Geometry->NumJoints());
6362   Цикл — for (int i = 0; i < Geometry->NumJoints(); ++i)
6364     Записывает в InJoints.col(i) значение Geometry->GetBindMatrices()[i].translation()
6366   Вызывает SolveForTemplateMesh(State, Geometry->GetMesh(0).Vertices(),fitToTargetOptions)
6367   Вызывает SetNeutralJointsTranslations(State, InJoints)
6369 Иначе
6371   Вызывает State.m->RigMeshes.resize(Geometry->GetNumLODs())
6372   Цикл — for (int lod = 0; lod < Geometry->GetNumLODs(); ++lod)
6374     Вызывает State.m->RigMeshes[lod].SetTriangles(m->meshTriangles[lod])
6375     Вызывает State.m->RigMeshes[lod].SetVertices(Geometry->GetMesh(lod).Vertices())
6376     Вызывает State.m->RigMeshes[lod].CalculateVertexNormals(false, VertexNormalComputationType::AreaWeighted, /*stableNormalize=*/true, m->threadPool.get())
6378   Записывает в State.m->JointBindMatrices значение Geometry->GetBindMatrices()
6379   Записывает в State.m->WorldMatrices значение Geometry->GetBindMatrices()
```

<a id="sym-497382"></a>

## BodyShapeEditor::GetRegionNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6383 · function

```
const std::vector<std::string> & BodyShapeEditor::GetRegionNames() const
```

Границы Ctags · строки 6383–6386

```
6385 Возвращает m->regionNames
```

<a id="sym-497383"></a>

## BodyShapeEditor::Blend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6388 · function

```
bool BodyShapeEditor::Blend(State & state,int RegionIndex,const std::vector<std::pair<float,const State * >> & States,BodyAttribute Type)
```

AST · строки 6388–6605

```
6390 Объявляет — const int numRegions = (int)m->regionNames.size();
6391 Объявляет — Eigen::VectorXf rawControls = state.m->RawControls;
6392 Объявляет — Eigen::Matrix3Xf VertexDeltas = state.m->VertexDeltas;
6393 Объявляет — Eigen::Matrix3Xf BodySeamDelta = state.m->BodySeamDelta;
6394 Объявляет — Eigen::Matrix3Xf JointDeltas = state.m->JointDeltas;
6395 Объявляет — float ScaleFactor = state.m->ScaleFactor;
6397 Если (VertexDeltas.size() == 0)
6399   Записывает в VertexDeltas значение Eigen::Matrix3Xf::Zero(3, m->rigGeometry->GetMesh(0).NumVertices())
6401 Если (BodySeamDelta.size() == 0)
6403   Записывает в BodySeamDelta значение Eigen::Matrix3Xf::Zero(3, m->rigGeometry->GetMesh(0).NumVertices())
6405 Если (JointDeltas.size() == 0)
6407   Записывает в JointDeltas значение Eigen::Matrix3Xf::Zero(3, m->rigGeometry->NumJoints())
6410 Объявляет — auto BlendRegion = [&](int idx) { if ((idx < 0) || (idx >= (int)m->regionNames.size())) { return; } // Anatomical joint-into-shape merges. The DNA exposes joint-only PCA // regions (`local_joint_upperarm_l`, `local_joint_lowerarm_l`, ...) // that aren't reachable from the shape-keyed iteration on their own
        // — `regionNames` keeps them as separate `joint_*` entries so engine
        // consumers don't need to change. For blending, we route each joint // region into the anatomically-adjacent shape region so a shape-side // iteration picks up both PCAs in one pass. Keep this table tight; // anything not listed here keeps the existing 1:1 behavior. static const std::map<std::string, std::string> jointMergedIntoShape = { { "bicep_l", "upperarm_l" }, { "bicep_r", "upperarm_r" }, { "forearm_l", "lowerarm_l" }, { "forearm_r", "lowerarm_r" }, }; // Joint-region names to drive `skeletonPcaControls["joint_*"]` and // `regionToJoints[*]` for this iteration: the literal region name // plus any anatomical alias from the table above. std::vector<std::string> jointRegions; jointRegions.push_back(m->regionNames[idx]); if (auto aliasIt = jointMergedIntoShape.find(m->regionNames[idx]); aliasIt != jointMergedIntoShape.end()) { jointRegions.push_back(aliasIt->second); } for (const auto& [alpha, otherState] : States) { if ((Type == BodyAttribute::Skeleton) || (Type == BodyAttribute::Both)) { std::set<int> visitedJoints; for (const std::string& jointRegion : jointRegions) { auto it = m->skeletonPcaControls.find("joint_" + jointRegion); if (it != m->skeletonPcaControls.end()) { rawControls(it->second) += alpha * (otherState->m->RawControls(it->second) - rawControls(it->second)); } if ((otherState->m->JointDeltas.size() > 0) || (state.m->JointDeltas.size() > 0)) { for (int ji : m->regionToJoints[jointRegion]) { if (!visitedJoints.insert(ji).second) continue; // dedupe across aliased regions if ((ji < otherState->m->JointDeltas.cols()) && (ji < state.m->JointDeltas.cols())) { // alpha * (other_scaled - state) — was `alpha*X - Y` // due to operator precedence which made t=0 collapse // JointDeltas to zero instead of leaving it at A. JointDeltas.col(ji) += alpha * ((otherState->m->VertexDeltaScale * otherState->m->JointDeltas.col(ji)) - state.m->JointDeltas.col(ji)); } else if (ji < otherState->m->JointDeltas.cols()) { JointDeltas.col(ji) += alpha * (otherState->m->VertexDeltaScale * otherState->m->JointDeltas.col(ji)); } else { JointDeltas.col(ji) -= alpha * state.m->JointDeltas.col(ji); } } } } } if ((Type == BodyAttribute::Shape) || (Type == BodyAttribute::Both)) { auto it = m->shapePcaControls.find(m->regionNames[idx]); if (it != m->shapePcaControls.end()) { rawControls(it->second) += alpha * (otherState->m->RawControls(it->second) - rawControls(it->second)); } auto it2 = m->partWeights.find(m->regionNames[idx]); if (it2 != m->partWeights.end()) { for (const auto& [vID, weight] : it2->second.NonzeroVerticesAndWeights()) { if ((otherState->m->VertexDeltas.size() > 0) || (state.m->VertexDeltas.size() > 0)) { if ((vID < otherState->m->VertexDeltas.cols()) && (vID < state.m->VertexDeltas.cols())) VertexDeltas.col(vID) += weight * alpha * ((otherState->m->VertexDeltaScale * otherState->m->VertexDeltas.col(vID)) - state.m->VertexDeltas.col(vID)); else if (vID < otherState->m->VertexDeltas.cols()) VertexDeltas.col(vID) += (weight * alpha * otherState->m->VertexDeltaScale) * (otherState->m->VertexDeltas.col(vID)); else if (vID < state.m->VertexDeltas.cols()) VertexDeltas.col(vID) -= weight * alpha * (state.m->VertexDeltas.col(vID)); } if ((otherState->m->BodySeamDelta.size() > 0) || (state.m->BodySeamDelta.size() > 0)) { if ((vID < otherState->m->BodySeamDelta.cols()) && (vID < state.m->BodySeamDelta.cols())) BodySeamDelta.col(vID) += weight * alpha * (otherState->m->BodySeamDelta.col(vID) - state.m->BodySeamDelta.col(vID)); else if (vID < otherState->m->BodySeamDelta.cols()) BodySeamDelta.col(vID) += weight * alpha * otherState->m->BodySeamDelta.col(vID); else if (vID < state.m->BodySeamDelta.cols()) BodySeamDelta.col(vID) -= weight * alpha * state.m->BodySeamDelta.col(vID); } } } } } };
6513 Если ((RegionIndex < 0) || (RegionIndex >= numRegions))
6515   Цикл — for (int idx = 0; idx < numRegions; ++idx)
6517     Вызывает BlendRegion(idx)
6523   Если ((Type == BodyAttribute::Skeleton) || (Type == BodyAttribute::Both))
6525     Перебор — for (const auto& [alpha, otherState] : States)
6527       Обновляет ScaleFactor операцией += с alpha * (otherState->m->ScaleFactor - ScaleFactor)
6531 Иначе
6533   Вызывает BlendRegion(RegionIndex)
6534   Если (state.m->UseSymmetry)
6536     Объявляет — auto it = m->symmetricPartMapping.find(m->regionNames[RegionIndex]);
6537     Если (it != m->symmetricPartMapping.end())
6539       Объявляет — const int SymmetricRegionIndex = GetItemIndex(m->regionNames, it->second);
6540       Если ((SymmetricRegionIndex != RegionIndex) && (SymmetricRegionIndex >= 0))
6542         Вызывает BlendRegion(SymmetricRegionIndex)
6548 Записывает в state.m->RawControls значение rawControls
6549 Записывает в state.m->ScaleFactor значение ScaleFactor
6553 Если (JointDeltas.squaredNorm() > 0)
6555   Записывает в state.m->JointDeltas значение JointDeltas
6557 Иначе
6559   Вызывает state.m->JointDeltas.setZero()
6568 Объявляет — const bool isGlobalBlend = (RegionIndex < 0) || (RegionIndex >= numRegions);
6569 Если (isGlobalBlend && state.m->faceState)
6571   Объявляет — Eigen::VectorXf faceVec = state.m->faceState->SerializeToVector();
6572   Перебор — for (const auto& [alpha, otherState] : States)
6574     Если (!otherState->m->faceState)
6574       Переходит к следующей итерации — continue;
6575     Объявляет — const Eigen::VectorXf otherVec = otherState->m->faceState->SerializeToVector();
6576     Если (otherVec.size() != faceVec.size())
6576       Переходит к следующей итерации — continue;
6577     Обновляет faceVec операцией += с alpha * (otherVec - faceVec)
6579   Вызывает state.m->faceState->DeserializeFromVector(faceVec)
6582 Если (VertexDeltas.squaredNorm() > 0)
6584   Записывает в state.m->VertexDeltas значение VertexDeltas
6586 Иначе
6588   Вызывает state.m->VertexDeltas.resize(3, 0)
6590 Если (BodySeamDelta.squaredNorm() > 0)
6592   Записывает в state.m->BodySeamDelta значение BodySeamDelta
6594 Иначе
6596   Вызывает state.m->BodySeamDelta.resize(3, 0)
6599 Вызывает UpdateGuiFromRawControls(state)
6600 Вызывает EvaluateState(state)
6601 Записывает в state.m->GuiControlsPrior значение state.m->GuiControls
6602 Вызывает state.m->TargetMeasurements.clear()
6604 Возвращает true
```

<a id="sym-497384"></a>

## BodyShapeEditor::Blend::__anon849f52d82902

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6411 · function

```
BodyShapeEditor::Blend::__anon849f52d82902(int idx)
```

Лямбда AST · строки 6411–6511

```
6410 Захват лямбды — [&]
6412 Если ((idx < 0) || (idx >= (int)m->regionNames.size()))
6414   Завершает вызов без значения
6424 Объявляет — static const std::map<std::string, std::string> jointMergedIntoShape = { { "bicep_l", "upperarm_l" }, { "bicep_r", "upperarm_r" }, { "forearm_l", "lowerarm_l" }, { "forearm_r", "lowerarm_r" }, };
6433 Объявляет — std::vector<std::string> jointRegions;
6434 Вызывает jointRegions.push_back(m->regionNames[idx])
6435 Если (auto aliasIt = jointMergedIntoShape.find(m->regionNames[idx]); aliasIt != jointMergedIntoShape.end())
6437   Вызывает jointRegions.push_back(aliasIt->second)
6440 Перебор — for (const auto& [alpha, otherState] : States)
6442   Если ((Type == BodyAttribute::Skeleton) || (Type == BodyAttribute::Both))
6444     Объявляет — std::set<int> visitedJoints;
6445     Перебор — for (const std::string& jointRegion : jointRegions)
6447       Объявляет — auto it = m->skeletonPcaControls.find("joint_" + jointRegion);
6448       Если (it != m->skeletonPcaControls.end())
6450         Обновляет rawControls(it->second) операцией += с alpha * (otherState->m->RawControls(it->second) - rawControls(it->second))
6452       Если ((otherState->m->JointDeltas.size() > 0) || (state.m->JointDeltas.size() > 0))
6454         Перебор — for (int ji : m->regionToJoints[jointRegion])
6456           Если (!visitedJoints.insert(ji).second)
6456             Переходит к следующей итерации — continue;
6457           Если ((ji < otherState->m->JointDeltas.cols()) && (ji < state.m->JointDeltas.cols()))
6462             Обновляет JointDeltas.col(ji) операцией += с alpha * ((otherState->m->VertexDeltaScale * otherState->m->JointDeltas.col(ji)) - state.m->JointDeltas.col(ji))
6464           Иначе
6464             Если (ji < otherState->m->JointDeltas.cols())
6466               Обновляет JointDeltas.col(ji) операцией += с alpha * (otherState->m->VertexDeltaScale * otherState->m->JointDeltas.col(ji))
6468             Иначе
6470               Обновляет JointDeltas.col(ji) операцией -= с alpha * state.m->JointDeltas.col(ji)
6476   Если ((Type == BodyAttribute::Shape) || (Type == BodyAttribute::Both))
6478     Объявляет — auto it = m->shapePcaControls.find(m->regionNames[idx]);
6479     Если (it != m->shapePcaControls.end())
6481       Обновляет rawControls(it->second) операцией += с alpha * (otherState->m->RawControls(it->second) - rawControls(it->second))
6484     Объявляет — auto it2 = m->partWeights.find(m->regionNames[idx]);
6485     Если (it2 != m->partWeights.end())
6487       Перебор — for (const auto& [vID, weight] : it2->second.NonzeroVerticesAndWeights())
6489         Если ((otherState->m->VertexDeltas.size() > 0) || (state.m->VertexDeltas.size() > 0))
6491           Если ((vID < otherState->m->VertexDeltas.cols()) && (vID < state.m->VertexDeltas.cols()))
6492             Обновляет VertexDeltas.col(vID) операцией += с weight * alpha * ((otherState->m->VertexDeltaScale * otherState->m->VertexDeltas.col(vID)) - state.m->VertexDeltas.col(vID))
6493           Иначе
6493             Если (vID < otherState->m->VertexDeltas.cols())
6494               Обновляет VertexDeltas.col(vID) операцией += с (weight * alpha * otherState->m->VertexDeltaScale) * (otherState->m->VertexDeltas.col(vID))
6495             Иначе
6495               Если (vID < state.m->VertexDeltas.cols())
6496                 Обновляет VertexDeltas.col(vID) операцией -= с weight * alpha * (state.m->VertexDeltas.col(vID))
6498         Если ((otherState->m->BodySeamDelta.size() > 0) || (state.m->BodySeamDelta.size() > 0))
6500           Если ((vID < otherState->m->BodySeamDelta.cols()) && (vID < state.m->BodySeamDelta.cols()))
6501             Обновляет BodySeamDelta.col(vID) операцией += с weight * alpha * (otherState->m->BodySeamDelta.col(vID) - state.m->BodySeamDelta.col(vID))
6502           Иначе
6502             Если (vID < otherState->m->BodySeamDelta.cols())
6503               Обновляет BodySeamDelta.col(vID) операцией += с weight * alpha * otherState->m->BodySeamDelta.col(vID)
6504             Иначе
6504               Если (vID < state.m->BodySeamDelta.cols())
6505                 Обновляет BodySeamDelta.col(vID) операцией -= с weight * alpha * state.m->BodySeamDelta.col(vID)
```

<a id="sym-497385"></a>

## BodyShapeEditor::GetMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6607 · function

```
bool BodyShapeEditor::GetMeasurements(Eigen::Ref<const Eigen::Matrix<float,3,-1>> combinedBodyAndFaceVertices,Eigen::VectorXf & measurements,std::vector<std::string> & measurementNames) const
```

AST · строки 6607–6637

```
6610 Если ((int)combinedBodyAndFaceVertices.cols() != m->rigGeometry->GetMesh(0).NumVertices())
6612   Вызывает CARBON_CRITICAL("vertices have incorrect size for combined body and face: {}, but expected {}", combinedBodyAndFaceVertices.cols(), m->rigGeometry->GetMesh(0).NumVertices())
6617 Объявляет — std::vector<BodyMeasurement> Constraints;
6618 Вызывает measurementNames.clear()
6619 Цикл — for (int i = 0; i < (int)m->Constraints.size(); ++i)
6621   Если (m->Constraints[i].GetType() != BodyMeasurement::type_t::Semantic)
6623     Вызывает Constraints.push_back(m->Constraints[i])
6624     Вызывает measurementNames.push_back(m->Constraints[i].GetName())
6627 Объявляет — Eigen::Matrix<float, 3, -1> vertexNormals;
6628 Вызывает m->triTopology->CalculateVertexNormals(combinedBodyAndFaceVertices, vertexNormals, VertexNormalComputationType::AreaWeighted, /*stableNormalize*/ true, m->threadPool.get())
6633 Вызывает BodyMeasurement::UpdateBodyMeasurementPoints(Constraints, combinedBodyAndFaceVertices, vertexNormals, *m->heTopology, m->threadPool.get())
6634 Записывает в measurements значение BodyMeasurement::GetBodyMeasurements(Constraints, combinedBodyAndFaceVertices, Eigen::VectorXf())
6636 Возвращает true
```

<a id="sym-497386"></a>

## BodyShapeEditor::GetMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6639 · function

```
bool BodyShapeEditor::GetMeasurements(Eigen::Ref<const Eigen::Matrix<float,3,-1>> faceVertices,Eigen::Ref<const Eigen::Matrix<float,3,-1>> bodyVertices,Eigen::VectorXf & measurements,std::vector<std::string> & measurementNames) const
```

AST · строки 6639–6660

```
6644 Если (m->bodyToCombinedMapping.empty())
6646   Вызывает CARBON_CRITICAL("body to combined mapping is missing")
6648 Если ((int)bodyVertices.cols() != (int)m->bodyToCombinedMapping.front().size())
6650   Вызывает CARBON_CRITICAL("incorrect body vertices size: {}, but expected {}", bodyVertices.cols(), m->bodyToCombinedMapping.front().size())
6652 Объявляет — Eigen::Matrix<float, 3, -1> combinedBodyAndFaceVertices = m->rigGeometry->GetMesh(0).Vertices();
6653 Если (faceVertices.cols() > combinedBodyAndFaceVertices.cols())
6655   Вызывает CARBON_CRITICAL("invalid number of face vertices: {}", faceVertices.cols())
6657 Записывает в combinedBodyAndFaceVertices.leftCols(faceVertices.cols()) значение faceVertices
6658 Записывает в combinedBodyAndFaceVertices(Eigen::all, m->bodyToCombinedMapping.front()) значение bodyVertices
6659 Возвращает GetMeasurements(combinedBodyAndFaceVertices, measurements, measurementNames)
```

<a id="sym-497387"></a>

## BodyShapeEditor::Private::CalcNeckSeamSkinningWeightsSnapConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6662 · function

```
SnapConfig<float> BodyShapeEditor::Private::CalcNeckSeamSkinningWeightsSnapConfig(int lod) const
```

Границы Ctags · строки 6662–6690

```
6664 Объявляет — SnapConfig<float> curSnapConfig;
6665 Записывает в curSnapConfig.sourceVertexIndices значение neckSeamIndices[0]
6667 Объявляет — const Eigen::Matrix<float, 3, -1>& curLodMeshVertices = combinedBodyArchetypeRigGeometry->GetMesh(lod).Vertices();
6668 Объявляет — const Eigen::Matrix<float, 3, -1>& lod0MeshVertices = combinedBodyArchetypeRigGeometry->GetMesh(0).Vertices();
6671 Цикл — for (size_t sInd = 0; sInd < curSnapConfig.sourceVertexIndices.size(); ++sInd)
6673   Объявляет — Eigen::Matrix<float, 3, 1> curSourceVert = lod0MeshVertices.col(curSnapConfig.sourceVertexIndices[sInd]);
6674   Объявляет — float closestDist2 = std::numeric_limits<float>::max();
6675   Объявляет — int closestVInd = 0;
6676   Цикл — for (int tInd = 0; tInd < curLodMeshVertices.cols(); ++tInd)
6678     Объявляет — float curDist2 = (curSourceVert - curLodMeshVertices.col(tInd)).squaredNorm();
6679     Если (curDist2 < closestDist2)
6681       Записывает в closestDist2 значение curDist2
6682       Записывает в closestVInd значение tInd
6686   Вызывает curSnapConfig.targetVertexIndices.emplace_back(closestVInd)
6689 Возвращает curSnapConfig
```

<a id="sym-497388"></a>

## BodyShapeEditor::GetVertexInfluenceWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6692 · function

```
void BodyShapeEditor::GetVertexInfluenceWeights(const State & state,std::vector<SparseMatrix<float>> & vertexInfluenceWeights) const
```

AST · строки 6692–6729

```
6694 Если (m->skinWeightsPCA.mean.size() > 0u)
6696   Вызывает vertexInfluenceWeights.resize(size_t(NumLODs()))
6697   Вызывает vertexInfluenceWeights.resize(NumLODs())
6698   Если (state.m->CustomSkinning.size() > 0)
6700     Записывает в vertexInfluenceWeights[0] значение state.m->CustomSkinning
6702   Иначе
6704     Записывает в vertexInfluenceWeights[0] значение m->skinWeightsPCA.calculateResult(state.m->GuiControls(m->globalIndices))
6706   Вызывает skinningweightutils::SortPruneAndRenormalizeSkinningWeights(vertexInfluenceWeights[0], GetMaxSkinWeights()[0])
6709   Объявляет — std::map<std::string, std::vector<BarycentricCoordinates<float>>> lod0MeshClosestPointBarycentricCoordinates;
6710   Если (m->combinedLodGenerationData)
6712     Вызывает m->combinedLodGenerationData->GetDriverMeshClosestPointBarycentricCoordinates(lod0MeshClosestPointBarycentricCoordinates)
6715   Цикл — for (int lod = 1; lod < NumLODs(); ++lod)
6717     Объявляет — std::vector<BarycentricCoordinates<float>> curLodBarycentricCoordinates = lod0MeshClosestPointBarycentricCoordinates.at( m->combinedLodGenerationData->HigherLodMeshNames()[lod - 1]);
6719     Вызывает skinningweightutils::PropagateSkinningWeightsToHigherLOD<float>(curLodBarycentricCoordinates, m->combinedBodyArchetypeRigGeometry->GetMesh(0).Vertices(), vertexInfluenceWeights[0], m->jointSkinningWeightLodPropagationMap[lod - 1], m->skinningWeightSnapConfigs[size_t(lod - 1)], *m->combinedBodyArchetypeRigGeometry, GetMaxSkinWeights()[size_t(lod)], vertexInfluenceWeights[size_t(lod)])
```

<a id="sym-497389"></a>

## BodyShapeEditor::GetJointIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6731 · function

```
int BodyShapeEditor::GetJointIndex(const std::string & JointName) const
```

Возвращает результат m->combinedBodyArchetypeRigGeometry->GetJointIndex с аргументами JointName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6731–6734

```
6733 Возвращает m->combinedBodyArchetypeRigGeometry->GetJointIndex(JointName)
```

<a id="sym-497390"></a>

## __anon849f52d82a11::TransformColumns

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6739 · function

```
Eigen::Matrix3Xf __anon849f52d82a11::TransformColumns(const Eigen::Transform<float,3,Eigen::Affine> & M,const Eigen::Ref<const Eigen::Matrix3Xf> & v)
```

AST · строки 6739–6748

```
6742 Объявляет — Eigen::Matrix3Xf out(3, v.cols());
6743 Объявляет — const Eigen::Matrix3f L = M.linear();
6744 Объявляет — const Eigen::Vector3f t = M.translation();
6745 Цикл — for (Eigen::Index i = 0; i < v.cols(); ++i)
6746   Записывает в out.col(i) значение L * v.col(i) + t
6747 Возвращает out
```

<a id="sym-497391"></a>

## BodyShapeEditor::ComposePoseFrame

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6752 · function

```
BodyShapeEditor::PoseFrame BodyShapeEditor::ComposePoseFrame(const State & state) const
```

AST · строки 6752–6767

```
6759 Если (state.m->EvaluatePose)
6761   Возвращает { state.m->JointBindMatrices, state.m->WorldMatrices }
6763 Объявляет — State copy(state);
6764 Записывает в copy.m->EvaluatePose значение true
6765 Вызывает EvaluateState(copy, CalcStrategy::Nonlinear, /*isEvaluatingPose=*/true)
6766 Возвращает { copy.m->JointBindMatrices, copy.m->WorldMatrices }
```

<a id="sym-497392"></a>

## BodyShapeEditor::RigidAttachmentToBind

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6769 · function

```
Eigen::Matrix3Xf BodyShapeEditor::RigidAttachmentToBind(const State & state,const std::string & jointName,const Eigen::Ref<const Eigen::Matrix3Xf> & posedVertices) const
```

AST · строки 6769–6808

```
6774 Объявляет — const int j = GetJointIndex(jointName);
6775 Если (j < 0)
6775   Возвращает {}
6776 Объявляет — const auto frame = ComposePoseFrame(state);
6777 Если (j >= (int)frame.bind.size() || j >= (int)frame.world.size())
6777   Возвращает {}
6780 Объявляет — const Eigen::Transform<float, 3, Eigen::Affine> M = frame.bind[(size_t)j] * frame.world[(size_t)j].inverse();
6782 Объявляет — Eigen::Matrix3Xf result = TransformColumns(M, posedVertices);
6797 Если (state.m->FloorOffsetApplied)
6799   Объявляет — State scratch(state);
6800   Записывает в scratch.m->FloorOffsetApplied значение false
6801   Вызывает EvaluateState(scratch)
6802   Объявляет — const float deltaY = (m->floorIndex >= 0) ? scratch.GetMesh(0).Vertices().row(1)[m->floorIndex] : scratch.GetMesh(0).Vertices().row(1).minCoeff();
6805   Обновляет result.row(1).array() операцией -= с deltaY
6807 Возвращает result
```

<a id="sym-497393"></a>

## BodyShapeEditor::BindToRigidAttachment

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditor.cpp, строка 6810 · function

```
Eigen::Matrix3Xf BodyShapeEditor::BindToRigidAttachment(const State & state,const std::string & jointName,const Eigen::Ref<const Eigen::Matrix3Xf> & bindVertices) const
```

AST · строки 6810–6824

```
6815 Объявляет — const int j = GetJointIndex(jointName);
6816 Если (j < 0)
6816   Возвращает {}
6817 Объявляет — const auto frame = ComposePoseFrame(state);
6818 Если (j >= (int)frame.bind.size() || j >= (int)frame.world.size())
6818   Возвращает {}
6821 Объявляет — const Eigen::Transform<float, 3, Eigen::Affine> M = frame.world[(size_t)j] * frame.bind[(size_t)j].inverse();
6823 Возвращает TransformColumns(M, bindVertices)
```

<a id="sym-497394"></a>

## __anon22af541f0111::ComputeNonDegenerateTargetMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 23 · function

```
Eigen::VectorXf __anon22af541f0111::ComputeNonDegenerateTargetMask(const Mesh<float> & mesh)
```

AST · строки 23–40

```
25 Если (mesh.NumVertices() == 0)
26   Возвращает Eigen::VectorXf()
28 Объявляет — Mesh<float> withNormals = mesh;
29 Если (withNormals.VertexNormals().cols() != withNormals.NumVertices())
30   Вызывает withNormals.CalculateVertexNormals()
32 Объявляет — bool invalid = false;
33 Объявляет — Eigen::VectorXf mask = geoutils::CalculateMaskBasedOnMeshTopology<float>(withNormals, invalid);
34 Если (invalid)
35   Вызывает LOG_WARNING("BodyShapeEditorTarget: target mesh topology is completely degenerate (mask all-zero)")
36 Иначе
37   Вызывает LOG_INFO("BodyShapeEditorTarget: non-degenerate mask — {} verts masked / {}", (int)(mask.array() == 0.0f).count(), (int)mask.size())
39 Возвращает mask
```

<a id="sym-497395"></a>

## BodyShapeEditorTarget::BodyShapeEditorTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 63 · function

```
BodyShapeEditorTarget::BodyShapeEditorTarget()
```

AST · строки 63–63

```
63 Инициализирует — : m(std::make_unique<Impl>())
63 Пустое тело функции.
```

<a id="sym-497396"></a>

## BodyShapeEditorTarget::~BodyShapeEditorTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 64 · prototype

```
BodyShapeEditorTarget::~BodyShapeEditorTarget()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497397"></a>

## BodyShapeEditorTarget::BodyShapeEditorTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 66 · function

```
BodyShapeEditorTarget::BodyShapeEditorTarget(const BodyShapeEditorTarget & other)
```

AST · строки 66–69

```
69 Инициализирует — : m(other.m ? std::make_unique<Impl>(*other.m) : std::make_unique<Impl>())
69 Пустое тело функции.
```

<a id="sym-497398"></a>

## BodyShapeEditorTarget::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 71 · function

```
BodyShapeEditorTarget & BodyShapeEditorTarget::operator =(const BodyShapeEditorTarget & other)
```

Границы Ctags · строки 71–76

```
73 Если (this != &other)
74   Записывает в m значение other.m ? std::make_unique<Impl>(*other.m) : std::make_unique<Impl>()
75 Возвращает *this
```

<a id="sym-497399"></a>

## BodyShapeEditorTarget::BodyShapeEditorTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 78 · prototype

```
BodyShapeEditorTarget::BodyShapeEditorTarget(BodyShapeEditorTarget &&)
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497400"></a>

## BodyShapeEditorTarget::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 79 · prototype

```
BodyShapeEditorTarget & BodyShapeEditorTarget::operator =(BodyShapeEditorTarget &&)
```

Явное объявление · строки 79–79

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497401"></a>

## BodyShapeEditorTarget::SetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 81 · function

```
BodyShapeEditorTarget & BodyShapeEditorTarget::SetMesh(MeshSlot slot,std::shared_ptr<const Mesh<float>> mesh)
```

Границы Ctags · строки 81–102

```
83 Объявляет — const auto idx = static_cast<size_t>(slot);
84 Если (idx >= Impl::kNumSlots)
84   Возвращает *this
85 Если (!m->meshes[idx] && mesh && m->primarySlot < 0)
86   Записывает в m->primarySlot значение static_cast<int>(idx)
87 Записывает в m->meshes[idx] значение std::move(mesh)
90 Если (m->meshes[idx] && m->meshes[idx]->NumVertices() > 0)
91   Записывает в m->nonDegenMasks[idx] значение ComputeNonDegenerateTargetMask(*m->meshes[idx])
92 Иначе
93   Записывает в m->nonDegenMasks[idx] значение Eigen::VectorXf()
95 Если (!m->meshes[idx] && m->primarySlot == static_cast<int>(idx))
97   Записывает в m->primarySlot значение -1
98   Цикл — for (size_t i = 0; i < Impl::kNumSlots; ++i)
99     Если (m->meshes[i])
99       Записывает в m->primarySlot значение static_cast<int>(i)
99       Выходит из ближайшего цикла или switch — break;
101 Возвращает *this
```

<a id="sym-497402"></a>

## BodyShapeEditorTarget::AddKeypoint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 104 · function

```
BodyShapeEditorTarget & BodyShapeEditorTarget::AddKeypoint(int vertex,Eigen::Vector3f pos)
```

Границы Ctags · строки 104–108

```
106 Вызывает m->keypoints.emplace_back(vertex, std::move(pos))
107 Возвращает *this
```

<a id="sym-497403"></a>

## BodyShapeEditorTarget::AddJointCorrespondence

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 110 · function

```
BodyShapeEditorTarget & BodyShapeEditorTarget::AddJointCorrespondence(int vertex,Eigen::Vector3f pos)
```

Границы Ctags · строки 110–114

```
112 Вызывает m->joints.emplace_back(vertex, std::move(pos))
113 Возвращает *this
```

<a id="sym-497404"></a>

## BodyShapeEditorTarget::SetLandmarks2D

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 116 · function

```
BodyShapeEditorTarget & BodyShapeEditorTarget::SetLandmarks2D(std::shared_ptr<LandmarkConstraints2D<float>> lm)
```

Границы Ctags · строки 116–120

```
118 Записывает в m->landmarks2D значение std::move(lm)
119 Возвращает *this
```

<a id="sym-497405"></a>

## BodyShapeEditorTarget::AddViewportConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 122 · function

```
BodyShapeEditorTarget & BodyShapeEditorTarget::AddViewportConstraints(Eigen::Matrix4f mvp,std::vector<Constraint2D> c)
```

Границы Ctags · строки 122–126

```
124 Вызывает m->viewports.emplace_back(std::move(mvp), std::move(c))
125 Возвращает *this
```

<a id="sym-497406"></a>

## BodyShapeEditorTarget::AddViewportConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 128 · function

```
BodyShapeEditorTarget & BodyShapeEditorTarget::AddViewportConstraints(std::vector<ViewportConstraints2D> list)
```

Границы Ctags · строки 128–132

```
130 Перебор — for (auto& vc : list)
130   Вызывает m->viewports.push_back(std::move(vc))
131 Возвращает *this
```

<a id="sym-497407"></a>

## BodyShapeEditorTarget::SetJointRotations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 134 · function

```
BodyShapeEditorTarget & BodyShapeEditorTarget::SetJointRotations(av::ConstArrayView<float> jointRotations)
```

Границы Ctags · строки 134–138

```
136 Вызывает m->jointRotations.assign(jointRotations.begin(), jointRotations.end())
137 Возвращает *this
```

<a id="sym-497408"></a>

## BodyShapeEditorTarget::MeshFor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 140 · function

```
std::shared_ptr<const Mesh<float>> BodyShapeEditorTarget::MeshFor(MeshSlot slot) const
```

AST · строки 140–145

```
142 Объявляет — const auto idx = static_cast<size_t>(slot);
143 Если (idx < Impl::kNumSlots && m->meshes[idx])
143   Возвращает m->meshes[idx]
144 Возвращает PrimaryMesh()
```

<a id="sym-497409"></a>

## BodyShapeEditorTarget::PrimaryMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 147 · function

```
std::shared_ptr<const Mesh<float>> BodyShapeEditorTarget::PrimaryMesh() const
```

AST · строки 147–151

```
149 Если (m->primarySlot < 0)
149   Возвращает nullptr
150 Возвращает m->meshes[static_cast<size_t>(m->primarySlot)]
```

<a id="sym-497410"></a>

## BodyShapeEditorTarget::HasMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 153 · function

```
bool BodyShapeEditorTarget::HasMesh(MeshSlot slot) const
```

AST · строки 153–157

```
155 Объявляет — const auto idx = static_cast<size_t>(slot);
156 Возвращает idx < Impl::kNumSlots && m->meshes[idx] != nullptr
```

<a id="sym-497411"></a>

## BodyShapeEditorTarget::HasAnyMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 159 · function

```
bool BodyShapeEditorTarget::HasAnyMesh() const
```

Результат определяет оператор >= для левого операнда m->primarySlot и правого операнда 0.

AST · строки 159–159

```
159 Возвращает m->primarySlot >= 0
```

<a id="sym-497412"></a>

## BodyShapeEditorTarget::Keypoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 161 · function

```
const std::vector<std::pair<int,Eigen::Vector3f>> & BodyShapeEditorTarget::Keypoints() const
```

Границы Ctags · строки 161–161

```
161 Возвращает m->keypoints
```

<a id="sym-497413"></a>

## BodyShapeEditorTarget::Joints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 162 · function

```
const std::vector<std::pair<int,Eigen::Vector3f>> & BodyShapeEditorTarget::Joints() const
```

Границы Ctags · строки 162–162

```
162 Возвращает m->joints
```

<a id="sym-497414"></a>

## BodyShapeEditorTarget::Viewports

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 163 · function

```
const std::vector<ViewportConstraints2D> & BodyShapeEditorTarget::Viewports() const
```

Границы Ctags · строки 163–163

```
163 Возвращает m->viewports
```

<a id="sym-497415"></a>

## BodyShapeEditorTarget::Landmarks2D

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 164 · function

```
std::shared_ptr<LandmarkConstraints2D<float>> BodyShapeEditorTarget::Landmarks2D() const
```

AST · строки 164–164

```
164 Возвращает m->landmarks2D
```

<a id="sym-497416"></a>

## BodyShapeEditorTarget::JointRotations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 165 · function

```
av::ConstArrayView<float> BodyShapeEditorTarget::JointRotations() const
```

AST · строки 165–165

```
165 Возвращает {m->jointRotations.data(), m->jointRotations.size()}
```

<a id="sym-497417"></a>

## BodyShapeEditorTarget::NonDegenerateMaskFor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodyShapeEditorTarget.cpp, строка 167 · function

```
const Eigen::VectorXf & BodyShapeEditorTarget::NonDegenerateMaskFor(MeshSlot slot) const
```

Границы Ctags · строки 167–173

```
169 Объявляет — static const Eigen::VectorXf kEmpty;
170 Объявляет — const auto idx = static_cast<size_t>(slot);
171 Если (idx >= Impl::kNumSlots)
171   Возвращает kEmpty
172 Возвращает m->nonDegenMasks[idx]
```

<a id="sym-497418"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 5–11

```
11 Пустое тело функции.
```

<a id="sym-497419"></a>

## BodySolveConfiguration::BodySolveConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 13 · function

```
BodySolveConfiguration::BodySolveConfiguration(Configuration b,Configuration f,Configuration r)
```

AST · строки 13–17

```
14 Инициализирует — : body(std::move(b)) , face(std::move(f)) , refinement(std::move(r))
17 Пустое тело функции.
```

<a id="sym-497420"></a>

## CreateBodySolveConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 19 · function

```
Configuration CreateBodySolveConfig()
```

AST · строки 19–75

```
26 Возвращает Configuration("BodySolve", { {"iterations", ConfigurationParameter(13, 1, 100)}, // ICP weight schedule {"icp", ConfigurationParameter(70.0f, 0.0f, 100.0f)}, {"icpEnd", ConfigurationParameter(70.0f, 0.0f, 100.0f)}, {"icpCurve", ConfigurationParameter(0, 0, 3)}, // ICP tolerance schedule (combined uses 50, so range bumped to 50). {"icpTol", ConfigurationParameter(50.0f, 0.0f, 50.0f)}, {"icpTolEnd", ConfigurationParameter(50.0f, 0.0f, 50.0f)}, {"icpTolCurve", ConfigurationParameter(0, 0, 3)}, // Normal compatibility threshold schedule {"normalCompat", ConfigurationParameter(0.8f, 0.0f, 1.0f)}, {"normalCompatEnd", ConfigurationParameter(0.8f, 0.0f, 1.0f)}, {"normalCompatCurve", ConfigurationParameter(0, 0, 3)}, // Keypoint weight schedule {"keypoint", ConfigurationParameter(1.0f, 0.0f, 200.0f)}, {"keypointEnd", ConfigurationParameter(1.0f, 0.0f, 200.0f)}, {"keypointCurve", ConfigurationParameter(0, 0, 3)}, // Pose-driver chain consistency: penalises adjacent drivers in a // joint chain (e.g. neck_01 → neck_02 → head) rotating in opposite // directions on the same axis. Cost = Σ ||c_i − c_{i+1}||² per axis. // 0 = off; small (0.1–1.0) is enough since each pair contributes its // squared difference. {"poseChain", ConfigurationParameter(2.0f, 0.0f, 100.0f)}, // Landmark2D weight schedule {"landmark2D", ConfigurationParameter(0.557f, 0.0f, 1.0f)}, {"landmark2DEnd", ConfigurationParameter(0.0f, 0.0f, 1.0f)}, {"landmark2DCurve", ConfigurationParameter(1, 0, 3)}, // Joint2D weight schedule {"joint2D", ConfigurationParameter(0.0f, 0.0f, 1.0f)}, {"joint2DEnd", ConfigurationParameter(0.0f, 0.0f, 1.0f)}, {"joint2DCurve", ConfigurationParameter(0, 0, 3)}, // Regularization weight schedules {"regGlobal", ConfigurationParameter(0.682f, 0.0f, 10.0f)}, {"regGlobalEnd", ConfigurationParameter(0.682f, 0.0f, 10.0f)}, {"regGlobalCurve", ConfigurationParameter(0, 0, 3)}, {"regLocal", ConfigurationParameter(1.0f, 0.0f, 10.0f)}, {"regLocalEnd", ConfigurationParameter(1.0f, 0.0f, 10.0f)}, {"regLocalCurve", ConfigurationParameter(0, 0, 3)}, {"regProportions", ConfigurationParameter(1.0f, 0.0f, 10.0f)}, {"regProportionsEnd",ConfigurationParameter(1.0f, 0.0f, 10.0f)}, {"regProportionsCurve", ConfigurationParameter(0, 0, 3)}, {"regPose", ConfigurationParameter(2.0f, 0.0f, 10.0f)}, {"regPoseEnd", ConfigurationParameter(0.5f, 0.0f, 10.0f)}, {"regPoseCurve", ConfigurationParameter(1, 0, 3)}, {"curveResampling", ConfigurationParameter(5, 1, 10)}, {"symmetry", ConfigurationParameter(false)}, {"logCostBreakdown", ConfigurationParameter(false)}, })
```

<a id="sym-497421"></a>

## CreateFaceSolveConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 77 · function

```
Configuration CreateFaceSolveConfig()
```

AST · строки 77–113

```
80 Возвращает Configuration("FaceSolve", { {"iterations", ConfigurationParameter(7, 1, 20)}, // ICP weight schedule {"icp", ConfigurationParameter(30.0f, 0.0f, 100.0f)}, {"icpEnd", ConfigurationParameter(30.0f, 0.0f, 100.0f)}, {"icpCurve", ConfigurationParameter(0, 0, 3)}, // ICP tolerance schedule {"icpTol", ConfigurationParameter(30.0f, 0.0f, 50.0f)}, {"icpTolEnd", ConfigurationParameter(30.0f, 0.0f, 50.0f)}, {"icpTolCurve", ConfigurationParameter(0, 0, 3)}, // Normal compatibility threshold schedule {"normalCompat", ConfigurationParameter(0.8f, 0.0f, 1.0f)}, {"normalCompatEnd", ConfigurationParameter(0.8f, 0.0f, 1.0f)}, {"normalCompatCurve", ConfigurationParameter(0, 0, 3)}, // Keypoint weight schedule {"keypoint", ConfigurationParameter(10.0f, 0.0f, 200.0f)}, {"keypointEnd", ConfigurationParameter(10.0f, 0.0f, 200.0f)}, {"keypointCurve", ConfigurationParameter(0, 0, 3)}, // Landmark2D weight schedule {"landmark2D", ConfigurationParameter(0.2f, 0.0f, 1.0f)}, {"landmark2DEnd", ConfigurationParameter(0.2f, 0.0f, 1.0f)}, {"landmark2DCurve", ConfigurationParameter(0, 0, 3)}, // Regularization {"modelRegularization", ConfigurationParameter(10.0f, 0.001f, 1000.0f)}, {"modelRegularizationEnd", ConfigurationParameter(10.0f, 0.001f, 1000.0f)}, {"modelRegularizationCurve", ConfigurationParameter(0, 0, 3)}, {"patchSmoothness", ConfigurationParameter(1.0f, 0.001f, 10.0f)}, {"patchSmoothnessEnd", ConfigurationParameter(1.0f, 0.001f, 10.0f)}, {"patchSmoothnessCurve", ConfigurationParameter(0, 0, 3)}, {"lmDamping", ConfigurationParameter(0.01f, 0.001f, 10.0f)}, {"curveResampling", ConfigurationParameter(5, 1, 10)}, {"logCostBreakdown", ConfigurationParameter(false)}, })
```

<a id="sym-497422"></a>

## CreateRefinementConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 115 · function

```
Configuration CreateRefinementConfig()
```

AST · строки 115–132

```
118 Возвращает Configuration("Refinement", { {"iterations", ConfigurationParameter(5, 0, 20)}, // Constraints {"vertexWeight", ConfigurationParameter(0.5f, 0.0f, 2.0f)}, {"keypoint", ConfigurationParameter(0.0f, 0.0f, 200.0f)}, {"landmark2D", ConfigurationParameter(0.0f, 0.0f, 1.0f)}, // Regularization {"laplacian", ConfigurationParameter(0.8f, 0.0f, 5.0f)}, {"bending", ConfigurationParameter(0.0f, 0.0f, 2.0f)}, {"strain", ConfigurationParameter(0.135f, 0.0f, 2.0f)}, {"vertexOffsetReg", ConfigurationParameter(0.0f, 0.0f, 1.0f)}, {"vertexReg", ConfigurationParameter(3e-3f, 1e-6f, 1e-1f)}, {"icpTol", ConfigurationParameter(5.95f, 0.0f, 50.0f)}, })
```

<a id="sym-497423"></a>

## ControlGroupsToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 134 · function

```
JsonElement ControlGroupsToJson(const std::map<std::string,std::vector<int>> & groups)
```

AST · строки 134–144

```
136 Объявляет — JsonElement result(JsonElement::JsonType::Object);
137 Перебор — for (const auto& [name, indices] : groups)
139   Объявляет — JsonElement arr(JsonElement::JsonType::Array);
140   Перебор — for (int idx : indices)
140     Вызывает arr.Append(JsonElement(idx))
141   Вызывает result.Insert(name, std::move(arr))
143 Возвращает result
```

<a id="sym-497424"></a>

## ControlGroupsFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 146 · function

```
bool ControlGroupsFromJson(std::map<std::string,std::vector<int>> & groups,const JsonElement & json)
```

AST · строки 146–158

```
148 Если (!json.IsObject())
148   Возвращает false
149 Перебор — for (const auto& [name, arr] : json.Map())
151   Если (!arr.IsArray())
151     Переходит к следующей итерации — continue;
152   Объявляет — std::vector<int> indices;
153   Перебор — for (const auto& idx : arr.Array())
154     Вызывает indices.push_back(idx.Get<int>())
155   Записывает в groups[name] значение std::move(indices)
157 Возвращает true
```

<a id="sym-497425"></a>

## SolveConfigurationToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 161 · function

```
JsonElement SolveConfigurationToJson(const BodySolveConfiguration & cfg)
```

AST · строки 161–168

```
163 Объявляет — JsonElement j(JsonElement::JsonType::Object);
164 Вызывает j.Insert("body", cfg.body.ToJson())
165 Вызывает j.Insert("face", cfg.face.ToJson())
166 Вызывает j.Insert("refinement", cfg.refinement.ToJson())
167 Возвращает j
```

<a id="sym-497426"></a>

## SolveConfigurationFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 170 · function

```
bool SolveConfigurationFromJson(BodySolveConfiguration & cfg,const JsonElement & json)
```

AST · строки 170–178

```
172 Если (!json.IsObject())
172   Возвращает false
173 Объявляет — std::vector<std::string> unused, unknown;
174 Если (json.Contains("body"))
174   Вызывает cfg.body.FromJson(json["body"], unused, unknown)
175 Если (json.Contains("face"))
175   Вызывает cfg.face.FromJson(json["face"], unused, unknown)
176 Если (json.Contains("refinement"))
176   Вызывает cfg.refinement.FromJson(json["refinement"], unused, unknown)
177 Возвращает true
```

<a id="sym-497427"></a>

## __anondced03c10111::SlotFromLegacyString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 182 · function

```
BodyShapeEditorTarget::MeshSlot __anondced03c10111::SlotFromLegacyString(const std::string & s)
```

AST · строки 182–187

```
184 Если (s == "head" || s == "face")
184   Возвращает BodyShapeEditorTarget::MeshSlot::Head
185 Если (s == "body")
185   Возвращает BodyShapeEditorTarget::MeshSlot::Body
186 Возвращает BodyShapeEditorTarget::MeshSlot::Combined
```

<a id="sym-497428"></a>

## __anondced03c10111::StepToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 189 · function

```
JsonElement __anondced03c10111::StepToJson(const SolveStep & step)
```

AST · строки 189–224

```
191 Объявляет — JsonElement s(JsonElement::JsonType::Object);
192 Вызывает s.Insert("name", JsonElement(step.name))
193 Вызывает s.Insert("enabled", JsonElement(step.enabled))
194 Вызывает s.Insert("kind", JsonElement((int)step.kind))
195 Если (!step.config.Parameters().empty())
196   Вызывает s.Insert("config", step.config.ToJson())
197 Вызывает s.Insert("targetSlot", JsonElement(static_cast<int>(step.targetSlot)))
198 Если (step.kind == StepKind::AdaptNeck)
200   Вызывает s.Insert("seamLockSide", JsonElement((int)step.seamLockSide))
201   Вызывает s.Insert("seamRings", JsonElement(step.seamRings))
202   Вызывает s.Insert("seamIterations",JsonElement(step.seamIterations))
203   Вызывает s.Insert("seamLaplacian", JsonElement(step.seamLaplacian))
205 Если (step.kind == StepKind::BodySolve && step.lockScale)
206   Вызывает s.Insert("lockScale", JsonElement(step.lockScale))
207 Если (!step.maskNames.empty())
209   Объявляет — JsonElement arr2(JsonElement::JsonType::Array);
210   Перебор — for (const auto& m : step.maskNames)
210     Вызывает arr2.Append(JsonElement(m))
211   Вызывает s.Insert("maskNames", std::move(arr2))
213 Объявляет — JsonElement cgroups(JsonElement::JsonType::Array);
214 Перебор — for (const auto& c : step.controlGroupNames)
214   Вызывает cgroups.Append(JsonElement(c))
215 Вызывает s.Insert("controlGroups", std::move(cgroups))
216 Если (!step.initialControls.empty())
218   Объявляет — JsonElement controls(JsonElement::JsonType::Object);
219   Перебор — for (const auto& [name, value] : step.initialControls)
220     Вызывает controls.Insert(name, JsonElement(static_cast<double>(value)))
221   Вызывает s.Insert("initialControls", std::move(controls))
223 Возвращает s
```

<a id="sym-497429"></a>

## __anondced03c10111::StepFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 226 · function

```
void __anondced03c10111::StepFromJson(SolveStep & step,const JsonElement & s,int version)
```

AST · строки 226–273

```
228 Если (s.Contains("name"))
228   Записывает в step.name значение s["name"].String()
229 Если (s.Contains("enabled"))
229   Записывает в step.enabled значение s["enabled"].Boolean()
240 Если (s.Contains("seamLockSide"))
240   Записывает в step.seamLockSide значение (SeamLockSide)s["seamLockSide"].Value<int>()
241 Если (s.Contains("seamRings"))
241   Записывает в step.seamRings значение s["seamRings"].Value<int>()
242 Если (s.Contains("seamIterations"))
242   Записывает в step.seamIterations значение s["seamIterations"].Value<int>()
243 Если (s.Contains("seamLaplacian"))
243   Записывает в step.seamLaplacian значение s["seamLaplacian"].Value<float>()
246 Если (s.Contains("lockScale"))
246   Записывает в step.lockScale значение s["lockScale"].Boolean()
249 Если (s.Contains("maskNames") && s["maskNames"].IsArray())
251   Перебор — for (const auto& m : s["maskNames"].Array())
251     Вызывает step.maskNames.push_back(m.String())
253 Иначе
253   Если (s.Contains("maskName") && !s["maskName"].String().empty())
255     Вызывает step.maskNames.push_back(s["maskName"].String())
257   Иначе
257     Если (s.Contains("masks") && s["masks"].IsArray())
259       Перебор — for (const auto& m : s["masks"].Array())
259         Вызывает step.maskNames.push_back(m.String())
263 Если (s.Contains("targetSlot"))
264   Записывает в step.targetSlot значение static_cast<BodyShapeEditorTarget::MeshSlot>(s["targetSlot"].Value<int>())
265 Иначе
265   Если (s.Contains("targetMesh") && s["targetMesh"].IsString())
266     Записывает в step.targetSlot значение SlotFromLegacyString(s["targetMesh"].String())
268 Если (s.Contains("controlGroups") && s["controlGroups"].IsArray())
269   Перебор — for (const auto& c : s["controlGroups"].Array())
269     Вызывает step.controlGroupNames.push_back(c.String())
270 Если (s.Contains("initialControls") && s["initialControls"].IsObject())
271   Перебор — for (const auto& [name, val] : s["initialControls"].Map())
272     Записывает в step.initialControls[name] значение val.Get<float>()
```

<a id="sym-497430"></a>

## __anondced03c10111::PopulateLegacyConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 277 · function

```
void __anondced03c10111::PopulateLegacyConfig(Configuration & out,const JsonElement & cfg,StepKind kind)
```

AST · строки 277–285

```
279 Объявляет — const char* key = (kind == StepKind::FaceSolve) ? "face" : (kind == StepKind::Refine) ? "refinement" : "body";
282 Если (!cfg.Contains(key) || !cfg[key].IsObject())
282   Завершает вызов без значения
283 Объявляет — std::vector<std::string> unused, unknown;
284 Вызывает out.FromJson(cfg[key], unused, unknown)
```

<a id="sym-497431"></a>

## __anondced03c10111::MakeConfigForKind

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 289 · function

```
Configuration __anondced03c10111::MakeConfigForKind(StepKind kind)
```

AST · строки 289–298

```
291 Выбор ветви — switch (kind)
293   Ветка StepKind::BodySolve
293     Возвращает CreateBodySolveConfig()
294   Ветка StepKind::FaceSolve
294     Возвращает CreateFaceSolveConfig()
295   Ветка StepKind::Refine
295     Возвращает CreateRefinementConfig()
296   Ветка default
296     Возвращает Configuration("Empty", {})
```

<a id="sym-497432"></a>

## __anondced03c10111::ExpandStepJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 304 · function

```
std::vector<SolveStep> __anondced03c10111::ExpandStepJson(const JsonElement & s,int version)
```

AST · строки 304–366

```
306 Объявляет — std::vector<SolveStep> out;
307 Объявляет — SolveStep base;
308 Вызывает StepFromJson(base, s, version)
310 Если (s.Contains("kind"))
312   Записывает в base.kind значение static_cast<StepKind>(s["kind"].Value<int>())
316   Записывает в base.config значение MakeConfigForKind(base.kind)
317   Если (s.Contains("config") && s["config"].IsObject())
319     Объявляет — const auto& cfg = s["config"];
320     Объявляет — const bool isLegacyNested = cfg.Contains("body") || cfg.Contains("face") || cfg.Contains("refinement");
321     Если (isLegacyNested)
323       Вызывает PopulateLegacyConfig(base.config, cfg, base.kind)
325     Иначе
327       Объявляет — std::vector<std::string> unused, unknown;
328       Вызывает base.config.FromJson(cfg, unused, unknown)
331   Вызывает out.push_back(std::move(base))
332   Возвращает out
336 Объявляет — const bool runAlign = s.Contains("runAlign") && s["runAlign"].Boolean();
337 Объявляет — const bool runBody = s.Contains("runBody") && s["runBody"].Boolean();
338 Объявляет — const bool runFace = s.Contains("runFace") && s["runFace"].Boolean();
339 Объявляет — const bool runRefine= s.Contains("runRefine") && s["runRefine"].Boolean();
340 Объявляет — const bool runScale = version < 2 && s.Contains("runScale") && s["runScale"].Boolean();
341 Объявляет — const bool anyAlign = runAlign || runScale;
343 Объявляет — auto pushKind = [&](StepKind k) { SolveStep st = base; st.kind = k; st.config = MakeConfigForKind(k); if (s.Contains("config") && s["config"].IsObject()) PopulateLegacyConfig(st.config, s["config"], k); out.push_back(std::move(st)); };
351 Если (anyAlign)
351   Вызывает pushKind(StepKind::Align)
352 Если (runBody)
352   Вызывает pushKind(StepKind::BodySolve)
353 Если (runFace)
353   Вызывает pushKind(StepKind::FaceSolve)
354 Если (runRefine)
354   Вызывает pushKind(StepKind::Refine)
356 Если (out.empty())
359   Записывает в base.kind значение StepKind::BodySolve
360   Записывает в base.config значение MakeConfigForKind(StepKind::BodySolve)
361   Если (s.Contains("config") && s["config"].IsObject())
362     Вызывает PopulateLegacyConfig(base.config, s["config"], StepKind::BodySolve)
363   Вызывает out.push_back(std::move(base))
365 Возвращает out
```

<a id="sym-497433"></a>

## __anondced03c10111::ExpandStepJson::__anondced03c10202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 343 · function

```
__anondced03c10111::ExpandStepJson::__anondced03c10202(StepKind k)
```

Лямбда AST · строки 343–350

```
343 Захват лямбды — [&]
344 Объявляет — SolveStep st = base;
345 Записывает в st.kind значение k
346 Записывает в st.config значение MakeConfigForKind(k)
347 Если (s.Contains("config") && s["config"].IsObject())
348   Вызывает PopulateLegacyConfig(st.config, s["config"], k)
349 Вызывает out.push_back(std::move(st))
```

<a id="sym-497434"></a>

## PipelineToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 370 · function

```
JsonElement PipelineToJson(const std::vector<SolveStep> & steps)
```

AST · строки 370–377

```
374 Объявляет — JsonElement arr(JsonElement::JsonType::Array);
375 Перебор — for (const auto& step : steps)
375   Вызывает arr.Append(StepToJson(step))
376 Возвращает arr
```

<a id="sym-497435"></a>

## PipelineFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 379 · function

```
bool PipelineFromJson(std::vector<SolveStep> & steps,const JsonElement & json)
```

AST · строки 379–399

```
382 Объявляет — const JsonElement* stepsArr = nullptr;
383 Объявляет — int version = 1;
384 Если (json.IsArray())
386   Записывает в stepsArr значение &json
388 Иначе
388   Если (json.IsObject())
390     Если (json.Contains("version"))
390       Записывает в version значение json["version"].Value<int>()
391     Если (json.Contains("steps") && json["steps"].IsArray())
391       Записывает в stepsArr значение &json["steps"]
393 Если (!stepsArr)
393   Возвращает false
394 Вызывает steps.clear()
395 Перебор — for (const auto& s : stepsArr->Array())
396   Перебор — for (auto& st : ExpandStepJson(s, version))
397     Вызывает steps.push_back(std::move(st))
398 Возвращает true
```

<a id="sym-497436"></a>

## PipelinePresetsToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 401 · function

```
JsonElement PipelinePresetsToJson(const std::map<std::string,std::vector<SolveStep>> & pipelines)
```

AST · строки 401–410

```
403 Объявляет — JsonElement result(JsonElement::JsonType::Object);
404 Вызывает result.Insert("version", JsonElement(2))
405 Объявляет — JsonElement items(JsonElement::JsonType::Object);
406 Перебор — for (const auto& [name, steps] : pipelines)
407   Вызывает items.Insert(name, PipelineToJson(steps))
408 Вызывает result.Insert("pipelines", std::move(items))
409 Возвращает result
```

<a id="sym-497437"></a>

## PipelinePresetsFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/BodySolveConfiguration.cpp, строка 412 · function

```
bool PipelinePresetsFromJson(std::map<std::string,std::vector<SolveStep>> & pipelines,const JsonElement & json)
```

AST · строки 412–442

```
414 Если (!json.IsObject())
414   Возвращает false
415 Объявляет — int version = 1;
416 Объявляет — const JsonElement* items = nullptr;
417 Если (json.Contains("version"))
417   Записывает в version значение json["version"].Value<int>()
418 Если (json.Contains("pipelines") && json["pipelines"].IsObject())
419   Записывает в items значение &json["pipelines"]
420 Иначе
421   Записывает в items значение &json
422 Если (!items->IsObject())
422   Возвращает false
424 Перебор — for (const auto& [name, stepsJson] : items->Map())
426   Объявляет — std::vector<SolveStep> steps;
428   Если (stepsJson.IsArray())
430     Вызывает steps.clear()
431     Перебор — for (const auto& s : stepsJson.Array())
432       Перебор — for (auto& st : ExpandStepJson(s, version))
433         Вызывает steps.push_back(std::move(st))
434     Записывает в pipelines[name] значение std::move(steps)
436   Иначе
436     Если (PipelineFromJson(steps, stepsJson))
438       Записывает в pipelines[name] значение std::move(steps)
441 Возвращает true
```

<a id="sym-497438"></a>

## __anon4a62e2020111::MaskSidecarPath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/PipelineBundle.cpp, строка 21 · function

```
std::string __anon4a62e2020111::MaskSidecarPath(const std::string & jsonPath)
```

AST · строки 21–24

```
23 Возвращает std::filesystem::path(jsonPath).replace_extension(".masks.bin").string()
```

<a id="sym-497439"></a>

## __anon4a62e2020111::WriteMaskBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/PipelineBundle.cpp, строка 26 · function

```
bool __anon4a62e2020111::WriteMaskBinary(const std::string & path,const std::map<std::string,VertexWeights<float>> & masks)
```

AST · строки 26–68

```
28 Объявляет — FILE* f = nullptr;
29 Ветка препроцессора — #ifdef _MSC_VER
30   Вызывает fopen_s(&f, path.c_str(), "wb")
31   Ветка препроцессора — #else
32     Записывает в f значение std::fopen(path.c_str(), "wb")
34 Если (!f)
34   Вызывает LOG_WARNING("PipelineBundle:WriteMaskBinary: cannot open {}", path)
34   Возвращает false
39 Объявляет — auto writeChecked = [&](const void* src, size_t elemSize, size_t n) -> bool { return std::fwrite(src, elemSize, n, f) == n; };
42 Объявляет — bool ok = true;
43 Объявляет — const uint32_t magic = kMaskMagic;
44 Объявляет — const uint32_t version = kMaskVersion;
45 Объявляет — const uint32_t n = static_cast<uint32_t>(masks.size());
46 Записывает в ok значение ok && writeChecked(&magic, sizeof(uint32_t), 1)
47 Записывает в ok значение ok && writeChecked(&version, sizeof(uint32_t), 1)
48 Записывает в ok значение ok && writeChecked(&n, sizeof(uint32_t), 1)
49 Перебор — for (const auto& [name, w] : masks)
51   Если (!ok)
51     Выходит из ближайшего цикла или switch — break;
52   Объявляет — const uint32_t nameLen = static_cast<uint32_t>(name.size());
53   Записывает в ok значение ok && writeChecked(&nameLen, sizeof(uint32_t), 1)
54   Если (ok && nameLen)
54     Записывает в ok значение writeChecked(name.data(), 1, nameLen)
55   Объявляет — const uint32_t count = static_cast<uint32_t>(w.NumVertices());
56   Записывает в ok значение ok && writeChecked(&count, sizeof(uint32_t), 1)
57   Если (ok && count)
57     Записывает в ok значение writeChecked(w.Weights().data(), sizeof(float), count)
59 Вызывает std::fclose(f)
60 Если (!ok)
62   Вызывает LOG_ERROR("PipelineBundle:WriteMaskBinary: short write on {} — removing truncated sidecar", path)
63   Объявляет — std::error_code ec;
64   Вызывает std::filesystem::remove(path, ec)
65   Возвращает false
67 Возвращает true
```

<a id="sym-497440"></a>

## __anon4a62e2020111::WriteMaskBinary::__anon4a62e2020202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/PipelineBundle.cpp, строка 39 · function

```
bool __anon4a62e2020111::WriteMaskBinary::__anon4a62e2020202(const void* src, size_t elemSize, size_t n)
```

Лямбда AST · строки 39–41

```
39 Захват лямбды — [&]
40 Возвращает std::fwrite(src, elemSize, n, f) == n
```

<a id="sym-497441"></a>

## __anon4a62e2020111::ReadMaskBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/PipelineBundle.cpp, строка 70 · function

```
bool __anon4a62e2020111::ReadMaskBinary(const std::string & path,std::map<std::string,VertexWeights<float>> & out)
```

AST · строки 70–132

```
75 Объявляет — constexpr uint32_t kMaxMasks = 10000;
76 Объявляет — constexpr uint32_t kMaxNameLen = 1024;
77 Объявляет — constexpr uint32_t kMaxVerts = 10 * 1000 * 1000;
79 Объявляет — FILE* f = nullptr;
80 Ветка препроцессора — #ifdef _MSC_VER
81   Вызывает fopen_s(&f, path.c_str(), "rb")
82   Ветка препроцессора — #else
83     Записывает в f значение std::fopen(path.c_str(), "rb")
85 Если (!f)
85   Возвращает false
86 Объявляет — uint32_t magic = 0, version = 0, n = 0;
87 Если (std::fread(&magic, sizeof(uint32_t), 1, f) != 1 || std::fread(&version, sizeof(uint32_t), 1, f) != 1 || std::fread(&n, sizeof(uint32_t), 1, f) != 1 || magic != kMaskMagic)
92   Вызывает std::fclose(f)
93   Вызывает LOG_WARNING("PipelineBundle:ReadMaskBinary: bad header in {}", path)
94   Возвращает false
96 Если (n > kMaxMasks)
98   Вызывает std::fclose(f)
99   Вызывает LOG_WARNING("PipelineBundle:ReadMaskBinary: mask count {} exceeds cap {} in {}", (int)n, (int)kMaxMasks, path)
101   Возвращает false
103 Цикл — for (uint32_t i = 0; i < n; ++i)
105   Объявляет — uint32_t nameLen = 0;
106   Если (std::fread(&nameLen, sizeof(uint32_t), 1, f) != 1)
106     Вызывает std::fclose(f)
106     Возвращает false
107   Если (nameLen > kMaxNameLen)
109     Вызывает std::fclose(f)
110     Вызывает LOG_WARNING("PipelineBundle:ReadMaskBinary: mask name length {} exceeds cap {} in {}", (int)nameLen, (int)kMaxNameLen, path)
112     Возвращает false
114   Объявляет — std::string name(nameLen, '\0');
115   Если (nameLen && std::fread(name.data(), 1, nameLen, f) != nameLen)
115     Вызывает std::fclose(f)
115     Возвращает false
116   Объявляет — uint32_t count = 0;
117   Если (std::fread(&count, sizeof(uint32_t), 1, f) != 1)
117     Вызывает std::fclose(f)
117     Возвращает false
118   Если (count > kMaxVerts)
120     Вызывает std::fclose(f)
121     Вызывает LOG_WARNING("PipelineBundle:ReadMaskBinary: mask '{}' vert count {} exceeds cap {} in {}", name, (int)count, (int)kMaxVerts, path)
123     Возвращает false
125   Объявляет — Eigen::VectorXf weights(count);
126   Если (count && std::fread(weights.data(), sizeof(float), count, f) != count)
126     Вызывает std::fclose(f)
126     Возвращает false
127   Записывает в out[name] значение VertexWeights<float>(weights)
129 Вызывает std::fclose(f)
130 Вызывает LOG_INFO("PipelineBundle:ReadMaskBinary: read {} masks from {} (version {})", (int)n, path, (int)version)
131 Возвращает true
```

<a id="sym-497442"></a>

## __anon4a62e2020111::PadToFull

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/PipelineBundle.cpp, строка 137 · function

```
VertexWeights<float> __anon4a62e2020111::PadToFull(VertexWeights<float> w,int fullN)
```

AST · строки 137–143

```
139 Если (fullN <= 0 || w.NumVertices() >= fullN)
139   Возвращает w
140 Объявляет — Eigen::VectorXf padded = Eigen::VectorXf::Zero(fullN);
141 Записывает в padded.head(w.NumVertices()) значение w.Weights()
142 Возвращает VertexWeights<float>(padded)
```

<a id="sym-497443"></a>

## __anon4a62e2020111::DeriveVertexCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/PipelineBundle.cpp, строка 145 · function

```
int __anon4a62e2020111::DeriveVertexCount(const BodyShapeEditor * bse)
```

AST · строки 145–154

```
147 Если (!bse)
147   Возвращает 0
148 Объявляет — const auto partNames = bse->GetPartWeightNames();
149 Объявляет — int maxN = 0;
150 Перебор — for (const auto& n : partNames)
151   Если (const auto* pw = bse->GetPartWeight(n))
152     Записывает в maxN значение std::max(maxN, (int)pw->Weights().size())
153 Возвращает maxN
```

<a id="sym-497444"></a>

## SavePipelineBundle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/PipelineBundle.cpp, строка 158 · function

```
bool SavePipelineBundle(const std::string & jsonPath,const PipelineBundle & bundle)
```

AST · строки 158–209

```
160 Если (jsonPath.empty())
160   Возвращает false
164 Объявляет — std::error_code ec;
165 Вызывает std::filesystem::create_directories(std::filesystem::path(jsonPath).parent_path(), ec)
166 Если (ec)
167   Вызывает LOG_WARNING("PipelineBundle:Save: create_directories failed for '{}': {}", jsonPath, ec.message())
171 Объявляет — JsonElement root(JsonElement::JsonType::Object);
174 Объявляет — JsonElement pipelinesSection(JsonElement::JsonType::Object);
175 Вызывает pipelinesSection.Insert("active", JsonElement(bundle.activePipeline))
176 Вызывает pipelinesSection.Insert("pipelines", PipelinePresetsToJson(bundle.pipelines))
177 Вызывает root.Insert("pipelines", std::move(pipelinesSection))
180 Если (!bundle.controlGroups.empty())
181   Вызывает root.Insert("controlGroups", ControlGroupsToJson(bundle.controlGroups))
184 Если (!bundle.maskGroups.empty())
186   Объявляет — JsonElement mg(JsonElement::JsonType::Object);
187   Перебор — for (const auto& [name, entries] : bundle.maskGroups)
189     Объявляет — JsonElement arr(JsonElement::JsonType::Array);
190     Перебор — for (const auto& e : entries)
190       Вызывает arr.Append(JsonElement(e))
191     Вызывает mg.Insert(name, std::move(arr))
193   Вызывает root.Insert("maskGroups", std::move(mg))
199 Если (!bundle.masks.empty())
201   Если (WriteMaskBinary(MaskSidecarPath(jsonPath), bundle.masks))
202     Вызывает root.Insert("masksStorage", JsonElement(std::string("binary")))
203   Иначе
204     Вызывает LOG_ERROR("PipelineBundle:Save: mask sidecar write failed — JSON will not reference it")
207 Вызывает WriteFile(jsonPath, WriteJson(root, 1))
208 Возвращает true
```

<a id="sym-497445"></a>

## LoadPipelineBundle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/src/PipelineBundle.cpp, строка 211 · function

```
bool LoadPipelineBundle(const std::string & jsonPath,BodyShapeEditor * bse,PipelineBundle & bundle)
```

AST · строки 211–306

```
213 Записывает в bundle значение PipelineBundle{}
214 Если (jsonPath.empty() || !std::filesystem::exists(jsonPath))
214   Возвращает false
216 Объявляет — const JsonElement root = ReadJson(ReadFile(jsonPath));
217 Если (!root.IsObject())
217   Возвращает false
221 Если (root.Contains("pipelines"))
223   Объявляет — const auto& p = root["pipelines"];
224   Если (p.IsObject() && p.Contains("pipelines"))
226     Вызывает PipelinePresetsFromJson(bundle.pipelines, p["pipelines"])
227     Если (p.Contains("active") && p["active"].IsString())
228       Записывает в bundle.activePipeline значение p["active"].String()
230   Иначе
230     Если (p.IsObject())
232       Вызывает PipelinePresetsFromJson(bundle.pipelines, p)
235 Иначе
235   Если (root.Contains("stepPipelines"))
241     Вызывает LOG_INFO("PipelineBundle:Load: encountered 'stepPipelines' (legacy) — skipping; use MigrateStepPipelinesJson if you need that format")
245 Если (root.Contains("controlGroups") && root["controlGroups"].IsObject())
246   Вызывает ControlGroupsFromJson(bundle.controlGroups, root["controlGroups"])
249 Если (root.Contains("maskGroups") && root["maskGroups"].IsObject())
251   Перебор — for (const auto& [name, arr] : root["maskGroups"].Map())
253     Если (!arr.IsArray())
253       Переходит к следующей итерации — continue;
254     Объявляет — std::vector<std::string> entries;
255     Перебор — for (const auto& e : arr.Array())
256       Если (e.IsString())
256         Вызывает entries.push_back(e.String())
257     Записывает в bundle.maskGroups[name] значение std::move(entries)
262 Объявляет — bool gotMasks = false;
263 Объявляет — const std::string binPath = MaskSidecarPath(jsonPath);
264 Если (std::filesystem::exists(binPath))
265   Записывает в gotMasks значение ReadMaskBinary(binPath, bundle.masks)
267 Если (!gotMasks)
269   Объявляет — const JsonElement* maskJson = nullptr;
270   Если (root.Contains("masks") && root["masks"].IsObject())
270     Записывает в maskJson значение &root["masks"]
271   Иначе
271     Если (root.Contains("externalMasks") && root["externalMasks"].IsObject())
272       Записывает в maskJson значение &root["externalMasks"]
273   Если (maskJson)
275     Объявляет — const int numVerts = DeriveVertexCount(bse);
276     Перебор — for (const auto& [name, _] : maskJson->Map())
278       Объявляет — VertexWeights<float> vw;
279       Вызывает vw.Load(*maskJson, name, numVerts)
280       Записывает в bundle.masks[name] значение std::move(vw)
288 Если (bse)
290   Объявляет — const int fullN = DeriveVertexCount(bse);
291   Перебор — for (auto& [_, w] : bundle.masks)
292     Если ((int)w.NumVertices() < fullN)
293       Записывает в w значение PadToFull(std::move(w), fullN)
294   Перебор — for (const auto& n : bse->GetPartWeightNames())
296     Если (bundle.masks.count(n))
296       Переходит к следующей итерации — continue;
297     Если (const auto* pw = bse->GetPartWeight(n))
298       Записывает в bundle.masks[n] значение PadToFull(*pw, fullN)
302 Вызывает LOG_INFO("PipelineBundle:Load: {} pipelines, {} controlGroups, {} masks, active='{}'", (int)bundle.pipelines.size(), (int)bundle.controlGroups.size(), (int)bundle.masks.size(), bundle.activePipeline)
305 Возвращает true
```

<a id="sym-497446"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/Algorithm.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–22

```
17 Объявляет — auto it = std::find(vec.begin(), vec.end(), item);
18 Если (it != vec.end())
19   Возвращает (int)std::distance(vec.begin(), it)
21 Возвращает -1
```

<a id="sym-497447"></a>

## ConcatenateVectorsWithMatchingEndPointsAndUnknownDirection

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/Algorithm.h, строка 29 · function

```
bool ConcatenateVectorsWithMatchingEndPointsAndUnknownDirection(const std::vector<T> & vector1,const std::vector<T> & vector2,std::vector<T> & mergedVector)
```

AST · строки 29–71

```
31 Если (vector1.empty() || vector2.empty())
34   Возвращает false
37 Объявляет — std::vector<T> newMergedVector;
38 Вызывает newMergedVector.reserve(vector1.size() + vector2.size() - 1)
39 Объявляет — bool success = false;
41 Если (vector2.front() == vector1.front())
43   Вызывает newMergedVector.insert(newMergedVector.begin(), vector1.rbegin(), vector1.rend())
44   Вызывает newMergedVector.insert(newMergedVector.end(), vector2.begin() + 1, vector2.end())
45   Записывает в success значение true
47 Иначе
47   Если (vector2.front() == vector1.back())
49     Вызывает newMergedVector.insert(newMergedVector.begin(), vector1.begin(), vector1.end())
50     Вызывает newMergedVector.insert(newMergedVector.end(), vector2.begin() + 1, vector2.end())
51     Записывает в success значение true
53   Иначе
53     Если (vector2.back() == vector1.front())
55       Вызывает newMergedVector.insert(newMergedVector.begin(), vector2.begin(), vector2.end())
56       Вызывает newMergedVector.insert(newMergedVector.end(), vector1.begin() + 1, vector1.end())
57       Записывает в success значение true
59     Иначе
59       Если (vector2.back() == vector1.back())
61         Вызывает newMergedVector.insert(newMergedVector.begin(), vector2.begin(), vector2.end())
62         Вызывает newMergedVector.insert(newMergedVector.end(), vector1.rbegin() + 1, vector1.rend())
63         Записывает в success значение true
66 Если (success)
68   Вызывает mergedVector.swap(newMergedVector)
70 Возвращает success
```

<a id="sym-497448"></a>

## from_u8string

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/Common.h, строка 19 · function

```
std::string from_u8string(const std::string & s)
```

AST · строки 19–22

```
21 Возвращает s
```

<a id="sym-497449"></a>

## from_u8string

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/Common.h, строка 24 · function

```
std::string from_u8string(std::string && s)
```

Возвращает результат std::move с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает std::move(s)
```

<a id="sym-497450"></a>

## from_u8string

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/Common.h, строка 30 · function

```
std::string from_u8string(const std::u8string & s)
```

AST · строки 30–33

```
32 Возвращает std::string(s.begin(), s.end())
```

<a id="sym-497451"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Format.h, строка 22 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::fmt)
```

Границы Ctags · строки 22–38

```
27 Объявляет — std::ostringstream s;
28 Если (std::is_floating_point<T>::value)
30   Операция — s << std::setprecision(std::numeric_limits<T>::max_digits10) << std::noshowpoint
31   Операция — s << value
32 Иначе
32   Если (std::is_enum<T>::value)
33     Операция — s << int(value)
34   Иначе
35     Операция — s << value
37 Возвращает s.str()
```

<a id="sym-497452"></a>

## to_string

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Format.h, строка 41 · function

```
std::string to_string(const bool & value)
```

AST · строки 41–43

```
42 Возвращает value ? "true" : "false"
```

<a id="sym-497453"></a>

## format

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Format.h, строка 48 · function

```
std::string format(Types &&...args)
```

AST · строки 48–50

```
49 Возвращает ::fmt::format(args ...)
```

<a id="sym-497454"></a>

## print

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Format.h, строка 53 · function

```
void print(Types &&...args)
```

AST · строки 53–55

```
54 Вызывает ::fmt::print(args ...)
```

<a id="sym-497455"></a>

## BasicFormat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Format.h, строка 60 · function

```
std::string BasicFormat(const std::string & str,Types &&...args)
```

AST · строки 60–86

```
61 Объявляет — std::vector<std::string> items = {to_string(args)...};
63 Объявляет — std::string output;
64 Объявляет — size_t pos = 0;
65 Объявляет — size_t itemIndex = 0;
66 Цикл с условием — while (true)
67   Объявляет — size_t nextItem = str.find("{}", pos);
68   Если (nextItem != std::string::npos)
69     Вызывает output.append(str.substr(pos, nextItem - pos))
70     Записывает в pos значение nextItem + 2
71     Если (itemIndex < items.size())
72       Вызывает output.append(items[itemIndex])
73       Операция — itemIndex++
74     Иначе
75       Выбрасывает исключение — throw std::logic_error("BasicFormat: missing argument");
77   Иначе
78     Если (itemIndex != items.size())
79       Выбрасывает исключение — throw std::logic_error("BasicFormat: too many arguments");
81     Вызывает output.append(str.substr(pos, str.length() - pos))
82     Возвращает output
85 Возвращает output
```

<a id="sym-497456"></a>

## format

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Format.h, строка 88 · function

```
std::string format()
```

AST · строки 88–88

```
88 Возвращает {}
```

<a id="sym-497457"></a>

## format

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Format.h, строка 91 · function

```
std::string format(Types &&...args)
```

Возвращает результат BasicFormat с аргументами args .... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает BasicFormat(args ...)
```

<a id="sym-497458"></a>

## print

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Format.h, строка 96 · function

```
void print(Types &&...args)
```

AST · строки 96–98

```
97 Вызывает printf("%s", format(args ...).c_str())
```

<a id="sym-497459"></a>

## GetIntegrationParams

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Integration.h, строка 24 · prototype

```
EPIC_CARBON_API Integration & GetIntegrationParams()
```

Комментарий исходника

```
@Brief Gets/Sets Integration struct to be used in the core tech lib

@returns Integraton parameters - singleton instance.
```

<a id="sym-497460"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Log.h, строка 10 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 10–22

```
14 Объявляет — const char* file = path;
15 Цикл с условием — while (*path)
16   Объявляет — const char c = *path++;
17   Если ((c == '/') || (c == '\\'))
18     Записывает в file значение path
21 Возвращает file
```

<a id="sym-497461"></a>

## Logger::Logger

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Logger.h, строка 34 · prototype

```
Logger::Logger()
```

[Разбор связанной реализации](symbols-0498.md#sym-497993)

Комментарий исходника

```
Default Constructor.
```

<a id="sym-497462"></a>

## Logger::Logger

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Logger.h, строка 42 · prototype

```
Logger::Logger(LogFunction logFunction_)
```

[Разбор связанной реализации](symbols-0498.md#sym-497994)

Комментарий исходника

```
Constructor.

@param[in] logFunction_ logging function provided from the external system. Initially set to DefaultLogger.
```

<a id="sym-497463"></a>

## Logger::~Logger

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Logger.h, строка 47 · prototype

```
Logger::~Logger()
```

[Разбор связанной реализации](symbols-0498.md#sym-497995)

Комментарий исходника

```
Destructor.
```

<a id="sym-497464"></a>

## Logger::Log

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Logger.h, строка 61 · function

```
void Logger::Log(LogLevel logLevel,const char * format,ARGS &&...params)
```

AST · строки 61–67

```
63 Если (logLevel != LogLevel::VERBOSE || m_logVerbose)
65   Вызывает m_logFunction(logLevel, format, params...)
```

<a id="sym-497465"></a>

## Logger::SetVerbose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Logger.h, строка 70 · function

```
void Logger::SetVerbose(bool enable)
```

Выполняет присваивание m_logVerbose из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в m_logVerbose значение enable
```

<a id="sym-497466"></a>

## Logger::DefaultLogger

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Logger.h, строка 73 · prototype

```
void Logger::DefaultLogger(LogLevel logLevel,const char * format,...)
```

[Разбор связанной реализации](symbols-0498.md#sym-497996)

<a id="sym-497467"></a>

## Pimpl::Pimpl

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Pimpl.h, строка 24 · function

```
Pimpl::Pimpl(std::unique_ptr<T,Deleter> && obj)
```

AST · строки 24–24

```
24 Инициализирует — : m_ptr(std::move(obj))
24 Пустое тело функции.
```

<a id="sym-497468"></a>

## Pimpl::Pimpl

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Pimpl.h, строка 25 · function

```
Pimpl::Pimpl(T * ptr)
```

AST · строки 25–25

```
25 Инициализирует — : m_ptr(ptr)
25 Пустое тело функции.
```

<a id="sym-497469"></a>

## Pimpl::~Pimpl

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Pimpl.h, строка 26 · prototype

```
Pimpl::~Pimpl()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497470"></a>

## Pimpl::Pimpl

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Pimpl.h, строка 27 · prototype

```
Pimpl::Pimpl(Pimpl &&)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497471"></a>

## Pimpl::Pimpl

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Pimpl.h, строка 28 · prototype

```
Pimpl::Pimpl(const Pimpl &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-497472"></a>

## Pimpl::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Pimpl.h, строка 29 · prototype

```
Pimpl & Pimpl::operator =(Pimpl &&)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497473"></a>

## Pimpl::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Pimpl.h, строка 30 · prototype

```
Pimpl & Pimpl::operator =(const Pimpl &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-497474"></a>

## Pimpl::operator ->

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Pimpl.h, строка 32 · function

```
T * Pimpl::operator ->()
```

Возвращает результат m_ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает m_ptr.get()
```

<a id="sym-497475"></a>

## Pimpl::operator ->

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Pimpl.h, строка 33 · function

```
const T * Pimpl::operator ->() const
```

Возвращает результат m_ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает m_ptr.get()
```

<a id="sym-497476"></a>

## Pimpl::operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Pimpl.h, строка 34 · function

```
T & Pimpl::operator *()
```

Границы Ctags · строки 34–34

```
34 Возвращает *m_ptr.get()
```

<a id="sym-497477"></a>

## Pimpl::operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Pimpl.h, строка 35 · function

```
const T & Pimpl::operator *() const
```

Границы Ctags · строки 35–35

```
35 Возвращает *m_ptr.get()
```

<a id="sym-497478"></a>

## Pimpl::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Pimpl.h, строка 36 · function

```
T * Pimpl::Get()
```

Возвращает результат m_ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает m_ptr.get()
```

<a id="sym-497479"></a>

## Pimpl::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/common/Pimpl.h, строка 37 · function

```
const T * Pimpl::Get() const
```

Возвращает результат m_ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает m_ptr.get()
```

<a id="sym-497480"></a>

## CameraModelOpenCV::CameraModelOpenCV

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelOpenCV.h, строка 46 · prototype

```
EIGEN_MAKE_ALIGNED_OPERATOR_NEW CameraModelOpenCV::CameraModelOpenCV()
```

Реализация для этой записи пока не установлена.

<a id="sym-497481"></a>

## CameraModelOpenCV::~CameraModelOpenCV

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelOpenCV.h, строка 56 · prototype

```
CameraModelOpenCV::~CameraModelOpenCV()
```

[Разбор связанной реализации](symbols-0498.md#sym-497998)

<a id="sym-497482"></a>

## CameraModelOpenCV::GetDistortionParams

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelOpenCV.h, строка 65 · prototype

```
const Eigen::Vector<T,5> & CameraModelOpenCV::GetDistortionParams() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497999)

<a id="sym-497483"></a>

## CameraModelOpenCV::SetDistortionParams

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelOpenCV.h, строка 74 · prototype

```
void CameraModelOpenCV::SetDistortionParams(const Eigen::Vector<T,5> & distortion)
```

[Разбор связанной реализации](symbols-0498.md#sym-498000)

<a id="sym-497484"></a>

## CameraModelPinhole::CameraModelPinhole

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 50 · prototype

```
CameraModelPinhole::CameraModelPinhole()
```

Реализация для этой записи пока не установлена.

<a id="sym-497485"></a>

## CameraModelPinhole::~CameraModelPinhole

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 60 · prototype

```
CameraModelPinhole::~CameraModelPinhole()
```

[Разбор связанной реализации](symbols-0499.md#sym-498002)

<a id="sym-497486"></a>

## CameraModelPinhole::GetIntrinsics

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 68 · prototype

```
const Eigen::Matrix<T,3,3,Eigen::DontAlign> & CameraModelPinhole::GetIntrinsics() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498003)

<a id="sym-497487"></a>

## CameraModelPinhole::SetIntrinsics

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 79 · prototype

```
void CameraModelPinhole::SetIntrinsics(const Eigen::Matrix<T,3,3,Eigen::DontAlign> & intrinsics)
```

[Разбор связанной реализации](symbols-0499.md#sym-498004)

<a id="sym-497488"></a>

## CameraModelPinhole::GetExtrinsics

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 90 · prototype

```
const Eigen::Matrix<T,3,4,Eigen::DontAlign> & CameraModelPinhole::GetExtrinsics() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498005)

<a id="sym-497489"></a>

## CameraModelPinhole::SetExtrinsics

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 101 · prototype

```
void CameraModelPinhole::SetExtrinsics(const Eigen::Matrix<T,3,4,Eigen::DontAlign> & extrinsics)
```

[Разбор связанной реализации](symbols-0499.md#sym-498006)

<a id="sym-497490"></a>

## CameraModelPinhole::GetWidth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 110 · prototype

```
int CameraModelPinhole::GetWidth() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498007)

<a id="sym-497491"></a>

## CameraModelPinhole::SetWidth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 119 · prototype

```
void CameraModelPinhole::SetWidth(const int width)
```

[Разбор связанной реализации](symbols-0499.md#sym-498008)

<a id="sym-497492"></a>

## CameraModelPinhole::GetHeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 128 · prototype

```
int CameraModelPinhole::GetHeight() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498009)

<a id="sym-497493"></a>

## CameraModelPinhole::SetHeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 137 · prototype

```
void CameraModelPinhole::SetHeight(const int height)
```

[Разбор связанной реализации](symbols-0499.md#sym-498010)

<a id="sym-497494"></a>

## CameraModelPinhole::GetLabel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 147 · prototype

```
std::string CameraModelPinhole::GetLabel() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498011)

<a id="sym-497495"></a>

## CameraModelPinhole::SetLabel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 156 · prototype

```
void CameraModelPinhole::SetLabel(std::string label)
```

[Разбор связанной реализации](symbols-0499.md#sym-498012)

<a id="sym-497496"></a>

## CameraModelPinhole::GetModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 165 · prototype

```
std::string CameraModelPinhole::GetModel() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498013)

<a id="sym-497497"></a>

## CameraModelPinhole::SetModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 174 · prototype

```
void CameraModelPinhole::SetModel(std::string model)
```

[Разбор связанной реализации](symbols-0499.md#sym-498014)

<a id="sym-497498"></a>

## AABBTree::node_t::node_t

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 53 · function

```
AABBTree::node_t::node_t(size_t start,size_t end)
```

AST · строки 53–55

```
54 Инициализирует — : range({ start, end })
55 Пустое тело функции.
```

<a id="sym-497499"></a>

## AABBTree::AABBTree

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 80 · function

```
AABBTree::AABBTree(const scalar_t * pointsData_,int numPoints_,const int * primitivesData_,int numPrimitives_,Types &&...args)
```

AST · строки 80–113

```
82 Инициализирует — : points(Eigen::Map<const point_data_t>(pointsData_, numPoints_, 3)), primitives(Eigen::Map<const primitive_data_t>(primitivesData_, numPrimitives_, 3)), comp(args ...)
87 Объявляет — const int numPrimitives = numPrimitives_;
90 Вызывает indices.resize(numPrimitives)
91 Вызывает std::iota(indices.begin(), indices.end(), 0)
94 Вызывает meta.resize(numPrimitives)
95 Цикл — for (auto i = 0; i < numPrimitives; i++)
97   Объявляет — const auto f = primitives.row(i);
98   Записывает в meta[i].edge0 значение points.row(f[1]) - points.row(f[0])
99   Записывает в meta[i].edge1 значение points.row(f[2]) - points.row(f[0])
100   Записывает в meta[i].normal значение meta[i].edge0.cross(meta[i].edge1)
101   Записывает в meta[i].centroid значение (points.row(f[0]) + points.row(f[1]) + points.row(f[2])) * (scalar_t(1.0 / 3.0))
102   Записывает в meta[i].a значение point_t(meta[i].edge0.dot(meta[i].edge0), meta[i].edge0.dot(meta[i].edge1), meta[i].edge1.dot(meta[i].edge1))
108 Вызывает nodes.reserve(numPrimitives * 4)
109 Вызывает nodes.emplace_back(0, indices.size())
112 Вызывает splitNode(0)
```

<a id="sym-497500"></a>

## AABBTree::AABBTree

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 116 · function

```
AABBTree::AABBTree(const Eigen::Ref<const point_data_t> & points_,const Eigen::Ref<const primitive_data_t> & primitives_,Types &&...args)
```

AST · строки 116–118

```
116 Инициализирует — : AABBTree(points_.data(), (int)points_.rows(), primitives_.data(), (int)primitives_.rows(), args ...)
118 Пустое тело функции.
```

<a id="sym-497501"></a>

## AABBTree::getAllPointsWithinDistance

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 122 · function

```
std::vector<std::tuple<int64_t,point_t,scalar_t>> AABBTree::getAllPointsWithinDistance(const Eigen::Ref<const point_t> & point,const scalar_t & distance,Types &&...args) const
```

AST · строки 122–199

```
124 Объявляет — std::vector<std::tuple<int64_t, point_t, scalar_t>> closestPoints;
126 Объявляет — scalar_t minDistance2 = distance * distance;
129 Объявляет — std::array<size_t, 200> stack;
130 Записывает в stack[0] значение 0
131 Объявляет — int stackIndex = 0;
133 Цикл с условием — while (stackIndex >= 0)
136   Объявляет — const node_t& node = nodes[stack[stackIndex]];
137   Операция — stackIndex--
140   Объявляет — scalar_t bbox_dist = 0.0;
141   Цикл — for (size_t d = 0; d < 3; d++)
143     Если (point[d] < node.bbox.first[d])
145       Обновляет bbox_dist операцией += с (point[d] - node.bbox.first[d]) * (point[d] - node.bbox.first[d])
147     Если (point[d] > node.bbox.second[d])
149       Обновляет bbox_dist операцией += с (point[d] - node.bbox.second[d]) * (point[d] - node.bbox.second[d])
152   Если (bbox_dist > minDistance2)
154     Переходит к следующей итерации — continue;
158   Если (node.children.first == invalid)
160     Объявляет — const auto numElements = node.range.second - node.range.first;
161     Цикл — for (size_t i = 0; i < numElements; i++)
163       Объявляет — const auto index = indices[node.range.first + i];
164       Если (comp.isCompatible(index, args...))
166         Объявляет — const auto [pointDistance, bary] = getClosestPointToPrimitive(point, index);
168         Если (pointDistance <= minDistance2)
170           Вызывает closestPoints.emplace_back(std::make_tuple(index, bary, pointDistance))
175   Иначе
178     Объявляет — const scalar_t d = point[node.dim] - node.split;
179     Если (d < scalar_t(0))
182       Операция — stackIndex++
183       Записывает в stack[stackIndex] значение node.children.second
184       Операция — stackIndex++
185       Записывает в stack[stackIndex] значение node.children.first
187     Иначе
190       Операция — stackIndex++
191       Записывает в stack[stackIndex] значение node.children.first
192       Операция — stackIndex++
193       Записывает в stack[stackIndex] значение node.children.second
198 Возвращает closestPoints
```

<a id="sym-497502"></a>

## AABBTree::Update

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 205 · function

```
void AABBTree::Update(TaskThreadPool * threadPool=nullptr)
```

AST · строки 205–227

```
207 Объявляет — const int numPrimitives = (int)primitives.rows();
208 Объявляет — auto updateMetaData = [&](int start, int end) { for (auto i = start; i < end; ++i) { const auto f = primitives.row(i); meta[i].edge0 = points.row(f[1]) - points.row(f[0]); meta[i].edge1 = points.row(f[2]) - points.row(f[0]); meta[i].normal = meta[i].edge0.cross(meta[i].edge1); meta[i].centroid = (points.row(f[0]) + points.row(f[1]) + points.row(f[2])) * (scalar_t(1.0 / 3.0)); meta[i].a = point_t(meta[i].edge0.dot(meta[i].edge0), meta[i].edge0.dot(meta[i].edge1), meta[i].edge1.dot(meta[i].edge1)); } };
222 Если (threadPool)
222   Вызывает threadPool->AddTaskRangeAndWait(numPrimitives, updateMetaData)
223 Иначе
223   Вызывает updateMetaData(0, numPrimitives)
226 Вызывает updateNode(0, 0, threadPool)
```

<a id="sym-497503"></a>

## AABBTree::Update::__anon492931170102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 209 · function

```
AABBTree::Update::__anon492931170102(int start, int end)
```

Лямбда AST · строки 209–221

```
208 Захват лямбды — [&]
210 Цикл — for (auto i = start; i < end; ++i)
212   Объявляет — const auto f = primitives.row(i);
213   Записывает в meta[i].edge0 значение points.row(f[1]) - points.row(f[0])
214   Записывает в meta[i].edge1 значение points.row(f[2]) - points.row(f[0])
215   Записывает в meta[i].normal значение meta[i].edge0.cross(meta[i].edge1)
216   Записывает в meta[i].centroid значение (points.row(f[0]) + points.row(f[1]) + points.row(f[2])) * (scalar_t(1.0 / 3.0))
217   Записывает в meta[i].a значение point_t(meta[i].edge0.dot(meta[i].edge0), meta[i].edge0.dot(meta[i].edge1), meta[i].edge1.dot(meta[i].edge1))
```

<a id="sym-497504"></a>

## AABBTree::Update

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 233 · function

```
void AABBTree::Update(const scalar_t * pointsData_,TaskThreadPool * threadPool=nullptr)
```

AST · строки 233–237

```
235 Операция — new (&points) Eigen::Map<const point_data_t>(pointsData_, points.rows(), 3)
236 Вызывает Update(threadPool)
```

<a id="sym-497505"></a>

## AABBTree::getClosestPoint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 241 · function

```
std::tuple<int64_t,point_t,scalar_t> AABBTree::getClosestPoint(const Eigen::Ref<const point_t> & point,const scalar_t & distance,Types &&...args) const
```

AST · строки 241–321

```
244 Объявляет — int64_t bestIndex = -1;
245 Объявляет — point_t bestBarycentric;
246 Объявляет — scalar_t bestDistance = distance * distance;
249 Объявляет — std::array<size_t, 200> stack;
250 Записывает в stack[0] значение 0
251 Объявляет — int stackIndex = 0;
253 Цикл с условием — while (stackIndex >= 0)
256   Объявляет — const node_t& node = nodes[stack[stackIndex]];
257   Операция — stackIndex--
260   Объявляет — scalar_t bbox_dist = 0.0;
261   Цикл — for (size_t d = 0; d < 3; d++)
263     Если (point[d] < node.bbox.first[d])
265       Обновляет bbox_dist операцией += с (point[d] - node.bbox.first[d]) * (point[d] - node.bbox.first[d])
267     Если (point[d] > node.bbox.second[d])
269       Обновляет bbox_dist операцией += с (point[d] - node.bbox.second[d]) * (point[d] - node.bbox.second[d])
272   Если (bbox_dist > bestDistance)
274     Переходит к следующей итерации — continue;
278   Если (node.children.first == invalid)
280     Объявляет — const auto numElements = node.range.second - node.range.first;
281     Цикл — for (size_t i = 0; i < numElements; i++)
283       Объявляет — const auto index = indices[node.range.first + i];
284       Если (comp.isCompatible(index, args ...))
286         Объявляет — const auto [pointDistance, bary] = getClosestPointToPrimitive(point, index);
288         Если (pointDistance < bestDistance)
290           Записывает в bestIndex значение index
291           Записывает в bestBarycentric значение bary
292           Записывает в bestDistance значение pointDistance
297   Иначе
300     Объявляет — const scalar_t d = point[node.dim] - node.split;
301     Если (d < scalar_t(0))
304       Операция — stackIndex++
305       Записывает в stack[stackIndex] значение node.children.second
306       Операция — stackIndex++
307       Записывает в stack[stackIndex] значение node.children.first
309     Иначе
312       Операция — stackIndex++
313       Записывает в stack[stackIndex] значение node.children.first
314       Операция — stackIndex++
315       Записывает в stack[stackIndex] значение node.children.second
320 Возвращает { bestIndex, bestBarycentric, bestDistance }
```

<a id="sym-497506"></a>

## AABBTree::intersectRay

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 323 · function

```
std::tuple<int,point_t,scalar_t> AABBTree::intersectRay(const Eigen::Ref<const point_t> & origin,const Eigen::Ref<const point_t> & direction) const
```

AST · строки 323–459

```
326 Объявляет — int bestIndex = -1;
327 Объявляет — point_t bestBarycentric;
328 Объявляет — scalar_t bestDistance = std::numeric_limits<scalar_t>::max();
331 Объявляет — std::array<size_t, 200> stack;
332 Записывает в stack[0] значение 0
333 Объявляет — int stackIndex = 0;
336 Объявляет — point_t invDir;
337 Цикл — for (int k = 0; k < invDir.size(); ++k)
339   Записывает в invDir[k] значение direction[k] != 0 ? scalar_t(1) / direction[k] : std::numeric_limits<scalar_t>::max()
342 Цикл с условием — while (stackIndex >= 0)
345   Объявляет — const node_t& node = nodes[stack[stackIndex]];
346   Операция — stackIndex--
349   Объявляет — scalar_t tmin;
350   Объявляет — scalar_t tmax;
351   Если (invDir[0] >= scalar_t(0))
353     Записывает в tmin значение (node.bbox.first[0] - origin[0]) * invDir[0]
354     Записывает в tmax значение (node.bbox.second[0] - origin[0]) * invDir[0]
356   Иначе
358     Записывает в tmin значение (node.bbox.second[0] - origin[0]) * invDir[0]
359     Записывает в tmax значение (node.bbox.first[0] - origin[0]) * invDir[0]
362   Объявляет — scalar_t tymin;
363   Объявляет — scalar_t tymax;
364   Если (invDir[1] >= scalar_t(0))
366     Записывает в tymin значение (node.bbox.first[1] - origin[1]) * invDir[1]
367     Записывает в tymax значение (node.bbox.second[1] - origin[1]) * invDir[1]
369   Иначе
371     Записывает в tymin значение (node.bbox.second[1] - origin[1]) * invDir[1]
372     Записывает в tymax значение (node.bbox.first[1] - origin[1]) * invDir[1]
375   Если ((tmin > tymax) || (tymin > tmax))
377     Переходит к следующей итерации — continue;
379   Если (tymin > tmin)
381     Записывает в tmin значение tymin
383   Если (tymax < tmax)
385     Записывает в tmax значение tymax
388   Объявляет — scalar_t tzmin;
389   Объявляет — scalar_t tzmax;
390   Если (invDir[2] >= scalar_t(0))
392     Записывает в tzmin значение (node.bbox.first[2] - origin[2]) * invDir[2]
393     Записывает в tzmax значение (node.bbox.second[2] - origin[2]) * invDir[2]
395   Иначе
397     Записывает в tzmin значение (node.bbox.second[2] - origin[2]) * invDir[2]
398     Записывает в tzmax значение (node.bbox.first[2] - origin[2]) * invDir[2]
401   Если ((tmin > tzmax) || (tzmin > tmax))
403     Переходит к следующей итерации — continue;
405   Если (tzmin > tmin)
407     Записывает в tmin значение tzmin
409   Если (tzmax < tmax)
411     Записывает в tmax значение tzmax
414   Если ((tmin > bestDistance) || (tmax < 0))
416     Переходит к следующей итерации — continue;
420   Если (node.children.first == invalid)
422     Объявляет — const auto numElements = node.range.second - node.range.first;
423     Цикл — for (size_t i = 0; i < numElements; i++)
425       Объявляет — const auto index = indices[node.range.first + i];
426       Объявляет — const auto [hit, bary, distance] = intersectRayPrimitive(origin, direction, index);
427       Если (hit && (distance >= scalar_t(0)) && (distance < bestDistance))
429         Записывает в bestIndex значение index
430         Записывает в bestBarycentric значение bary
431         Записывает в bestDistance значение distance
435   Иначе
438     Объявляет — const scalar_t d = direction[node.dim];
439     Если (d < scalar_t(0))
442       Операция — stackIndex++
443       Записывает в stack[stackIndex] значение node.children.second
444       Операция — stackIndex++
445       Записывает в stack[stackIndex] значение node.children.first
447     Иначе
450       Операция — stackIndex++
451       Записывает в stack[stackIndex] значение node.children.first
452       Операция — stackIndex++
453       Записывает в stack[stackIndex] значение node.children.second
458 Возвращает { bestIndex, bestBarycentric, bestDistance }
```

<a id="sym-497507"></a>

## AABBTree::intersectRayBidirectional

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 466 · function

```
std::tuple<int,point_t,scalar_t> AABBTree::intersectRayBidirectional(const Eigen::Ref<const point_t> & origin,const Eigen::Ref<const point_t> & direction) const
```

AST · строки 466–603

```
469 Объявляет — int bestIndex = -1;
470 Объявляет — point_t bestBarycentric;
471 Объявляет — scalar_t bestDistance = std::numeric_limits<scalar_t>::max();
474 Объявляет — std::array<size_t, 200> stack;
475 Записывает в stack[0] значение 0
476 Объявляет — int stackIndex = 0;
479 Объявляет — point_t invDir;
480 Цикл — for (int k = 0; k < invDir.size(); ++k)
482   Записывает в invDir[k] значение direction[k] != 0 ? scalar_t(1) / direction[k] : std::numeric_limits<scalar_t>::max()
485 Цикл с условием — while (stackIndex >= 0)
488   Объявляет — const node_t& node = nodes[stack[stackIndex]];
489   Операция — stackIndex--
492   Объявляет — scalar_t tmin;
493   Объявляет — scalar_t tmax;
494   Если (invDir[0] >= scalar_t(0))
496     Записывает в tmin значение (node.bbox.first[0] - origin[0]) * invDir[0]
497     Записывает в tmax значение (node.bbox.second[0] - origin[0]) * invDir[0]
499   Иначе
501     Записывает в tmin значение (node.bbox.second[0] - origin[0]) * invDir[0]
502     Записывает в tmax значение (node.bbox.first[0] - origin[0]) * invDir[0]
505   Объявляет — scalar_t tymin;
506   Объявляет — scalar_t tymax;
507   Если (invDir[1] >= scalar_t(0))
509     Записывает в tymin значение (node.bbox.first[1] - origin[1]) * invDir[1]
510     Записывает в tymax значение (node.bbox.second[1] - origin[1]) * invDir[1]
512   Иначе
514     Записывает в tymin значение (node.bbox.second[1] - origin[1]) * invDir[1]
515     Записывает в tymax значение (node.bbox.first[1] - origin[1]) * invDir[1]
518   Если ((tmin > tymax) || (tymin > tmax))
520     Переходит к следующей итерации — continue;
522   Если (tymin > tmin)
524     Записывает в tmin значение tymin
526   Если (tymax < tmax)
528     Записывает в tmax значение tymax
531   Объявляет — scalar_t tzmin;
532   Объявляет — scalar_t tzmax;
533   Если (invDir[2] >= scalar_t(0))
535     Записывает в tzmin значение (node.bbox.first[2] - origin[2]) * invDir[2]
536     Записывает в tzmax значение (node.bbox.second[2] - origin[2]) * invDir[2]
538   Иначе
540     Записывает в tzmin значение (node.bbox.second[2] - origin[2]) * invDir[2]
541     Записывает в tzmax значение (node.bbox.first[2] - origin[2]) * invDir[2]
544   Если ((tmin > tzmax) || (tzmin > tmax))
546     Переходит к следующей итерации — continue;
548   Если (tzmin > tmin)
550     Записывает в tmin значение tzmin
552   Если (tzmax < tmax)
554     Записывает в tmax значение tzmax
557   Если ((tmin > bestDistance) || (tmax < -bestDistance))
559     Переходит к следующей итерации — continue;
563   Если (node.children.first == invalid)
565     Объявляет — const auto numElements = node.range.second - node.range.first;
566     Цикл — for (size_t i = 0; i < numElements; i++)
568       Объявляет — const auto index = indices[node.range.first + i];
569       Объявляет — const auto [hit, bary, distance] = intersectRayPrimitive(origin, direction, index);
570       Объявляет — const auto absDistance = fabs(distance);
571       Если (hit && (absDistance < bestDistance))
573         Записывает в bestIndex значение index
574         Записывает в bestBarycentric значение bary
575         Записывает в bestDistance значение absDistance
579   Иначе
582     Объявляет — const scalar_t d = direction[node.dim];
583     Если (d < scalar_t(0))
586       Операция — stackIndex++
587       Записывает в stack[stackIndex] значение node.children.second
588       Операция — stackIndex++
589       Записывает в stack[stackIndex] значение node.children.first
591     Иначе
594       Операция — stackIndex++
595       Записывает в stack[stackIndex] значение node.children.first
596       Операция — stackIndex++
597       Записывает в stack[stackIndex] значение node.children.second
602 Возвращает { bestIndex, bestBarycentric, bestDistance }
```

<a id="sym-497508"></a>

## AABBTree::getClosestPointToPrimitive

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 607 · function

```
std::tuple<scalar_t,point_t> AABBTree::getClosestPointToPrimitive(const Eigen::Ref<const point_t> & point,const size_t index) const
```

AST · строки 607–740

```
609 Объявляет — const auto f = primitives.row(index);
610 Объявляет — const auto& m = meta[index];
611 Объявляет — const auto diff = point - points.row(f[0]);
612 Объявляет — const scalar_t b0 = -diff.dot(m.edge0);
613 Объявляет — const scalar_t b1 = -diff.dot(m.edge1);
614 Объявляет — scalar_t f00 = b0;
615 Объявляет — scalar_t f10 = b0 + m.a[0];
616 Объявляет — scalar_t f01 = b0 + m.a[1];
617 Объявляет — point2_t p0;
618 Объявляет — point2_t p1;
619 Объявляет — point2_t p;
620 Объявляет — scalar_t dt1;
621 Объявляет — scalar_t h0;
622 Объявляет — scalar_t h1;
624 Если (f00 >= scalar_t(0))
626   Если (f01 >= scalar_t(0))
628     Вызывает getMinEdge02(m.a[2], b1, p)
630   Иначе
632     Записывает в p0[0] значение scalar_t(0)
633     Записывает в p0[1] значение f00 / (f00 - f01)
634     Записывает в p1[0] значение f01 / (f01 - f10)
635     Записывает в p1[1] значение scalar_t(1) - p1[0]
636     Записывает в dt1 значение p1[1] - p0[1]
637     Записывает в h0 значение dt1 * (m.a[2] * p0[1] + b1)
638     Если (h0 >= scalar_t(0))
640       Вызывает getMinEdge02(m.a[2], b1, p)
642     Иначе
644       Записывает в h1 значение dt1 * (m.a[1] * p1[0] + m.a[2] * p1[1] + b1)
645       Если (h1 <= scalar_t(0))
647         Вызывает getMinEdge12(m.a[1], m.a[2], b1, f10, f01, p)
649       Иначе
651         Вызывает getMinInterior(p0, h0, p1, h1, p)
656 Иначе
656   Если (f01 <= scalar_t(0))
658     Если (f10 <= scalar_t(0))
660       Вызывает getMinEdge12(m.a[1], m.a[2], b1, f10, f01, p)
662     Иначе
664       Записывает в p0[0] значение f00 / (f00 - f10)
665       Записывает в p0[1] значение scalar_t(0)
666       Записывает в p1[0] значение f01 / (f01 - f10)
667       Записывает в p1[1] значение scalar_t(1) - p1[0]
668       Записывает в h0 значение p1[1] * (m.a[1] * p0[0] + b1)
669       Если (h0 >= scalar_t(0))
671         Записывает в p значение p0
673       Иначе
675         Записывает в h1 значение p1[1] * (m.a[1] * p1[0] + m.a[2] * p1[1] + b1)
676         Если (h1 <= scalar_t(0))
678           Вызывает getMinEdge12(m.a[1], m.a[2], b1, f10, f01, p)
680         Иначе
682           Вызывает getMinInterior(p0, h0, p1, h1, p)
687   Иначе
687     Если (f10 <= scalar_t(0))
689       Записывает в p0[0] значение scalar_t(0)
690       Записывает в p0[1] значение f00 / (f00 - f01)
691       Записывает в p1[0] значение f01 / (f01 - f10)
692       Записывает в p1[1] значение scalar_t(1) - p1[0]
693       Записывает в dt1 значение p1[1] - p0[1]
694       Записывает в h0 значение dt1 * (m.a[2] * p0[1] + b1)
695       Если (h0 >= scalar_t(0))
697         Вызывает getMinEdge02(m.a[2], b1, p)
699       Иначе
701         Записывает в h1 значение dt1 * (m.a[1] * p1[0] + m.a[2] * p1[1] + b1)
702         Если (h1 <= scalar_t(0))
704           Вызывает getMinEdge12(m.a[1], m.a[2], b1, f10, f01, p)
706         Иначе
708           Вызывает getMinInterior(p0, h0, p1, h1, p)
712     Иначе
714       Записывает в p0[0] значение f00 / (f00 - f10)
715       Записывает в p0[1] значение scalar_t(0)
716       Записывает в p1[0] значение scalar_t(0)
717       Записывает в p1[1] значение f00 / (f00 - f01)
718       Записывает в h0 значение p1[1] * (m.a[1] * p0[0] + b1)
719       Если (h0 >= scalar_t(0))
721         Записывает в p значение p0
723       Иначе
725         Записывает в h1 значение p1[1] * (m.a[2] * p1[1] + b1)
726         Если (h1 <= scalar_t(0))
728           Вызывает getMinEdge02(m.a[2], b1, p)
730         Иначе
732           Вызывает getMinInterior(p0, h0, p1, h1, p)
737 Объявляет — const point_t bc{ scalar_t(1) - p[0] - p[1], p[0], p[1] };
738 Объявляет — point_t closestPoint = points.row(f[0]) + p[0] * m.edge0 + p[1] * m.edge1;
739 Возвращает { (point - closestPoint).squaredNorm(), bc }
```

<a id="sym-497509"></a>

## AABBTree::getMinEdge02

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 742 · function

```
void AABBTree::getMinEdge02(const scalar_t & a11,const scalar_t & b1,point2_t & p) const
```

AST · строки 742–757

```
744 Записывает в p[0] значение scalar_t(0)
745 Если (b1 >= scalar_t(0))
747   Записывает в p[1] значение scalar_t(0)
749 Иначе
749   Если (a11 + b1 <= scalar_t(0))
751     Записывает в p[1] значение scalar_t(1)
753   Иначе
755     Записывает в p[1] значение -b1 / a11
```

<a id="sym-497510"></a>

## AABBTree::getMinEdge12

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 759 · function

```
void AABBTree::getMinEdge12(const scalar_t & a01,const scalar_t & a11,const scalar_t & b1,const scalar_t & f10,const scalar_t & f01,point2_t & p) const
```

AST · строки 759–779

```
761 Объявляет — const scalar_t h0 = a01 + b1 - f10;
762 Если (h0 >= scalar_t(0))
764   Записывает в p[1] значение scalar_t(0)
766 Иначе
768   Объявляет — scalar_t h1 = a11 + b1 - f01;
769   Если (h1 <= scalar_t(0))
771     Записывает в p[1] значение scalar_t(1)
773   Иначе
775     Записывает в p[1] значение h0 / (h0 - h1)
778 Записывает в p[0] значение scalar_t(1) - p[1]
```

<a id="sym-497511"></a>

## AABBTree::getMinInterior

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 781 · function

```
void AABBTree::getMinInterior(const point2_t & p0,const scalar_t & h0,const point2_t & p1,const scalar_t & h1,point2_t & p) const
```

AST · строки 781–785

```
783 Объявляет — const scalar_t z = h0 / (h0 - h1);
784 Записывает в p значение (scalar_t(1) - z) * p0 + z * p1
```

<a id="sym-497512"></a>

## AABBTree::intersectRayPrimitive

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 788 · function

```
std::tuple<bool,point_t,scalar_t> AABBTree::intersectRayPrimitive(const Eigen::Ref<const point_t> & origin,const Eigen::Ref<const point_t> & direction,const size_t & index) const
```

AST · строки 788–821

```
792 Объявляет — const auto f = primitives.row(index);
793 Объявляет — const auto& m = meta[index];
794 Объявляет — const auto v0 = points.row(f[0]);
796 Объявляет — const point_t pvec = direction.cross(m.edge1);
797 Объявляет — const scalar_t det = m.edge0.dot(pvec);
799 Если (det == 0)
801   Возвращает { false, point_t::Zero(), scalar_t(0) }
803 Объявляет — const scalar_t inv_det = scalar_t(1) / det;
805 Объявляет — const point_t tvec = origin - v0;
806 Объявляет — const scalar_t u = tvec.dot(pvec) * inv_det;
807 Если ((u < scalar_t(-eps)) || (u > scalar_t(1 + eps)))
809   Возвращает { false, point_t::Zero(), scalar_t(0) }
812 Объявляет — const point_t qvec = tvec.cross(m.edge0);
813 Объявляет — const scalar_t v = direction.dot(qvec) * inv_det;
814 Если ((v < scalar_t(-eps)) || (u + v > scalar_t(1 + eps)))
816   Возвращает { false, point_t::Zero(), scalar_t(0) }
819 Объявляет — const scalar_t t = m.edge1.dot(qvec) * inv_det;
820 Возвращает { true, point_t(scalar_t(1) - u - v, u, v), t }
```

<a id="sym-497513"></a>

## AABBTree::splitNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 824 · function

```
void AABBTree::splitNode(size_t index)
```

AST · строки 824–884

```
827 Объявляет — auto& node = nodes[index];
830 Объявляет — const size_t numElements = node.range.second - node.range.first;
831 Если (numElements <= leafSize)
834   Записывает в node.bbox значение primitiveBoundingBox(node.range.first, node.range.second)
835   Завершает вызов без значения
839 Записывает в node.bbox значение centroidBoundingBox(node.range.first, node.range.second)
842 Объявляет — const auto size = node.bbox.second - node.bbox.first;
843 Вызывает size.maxCoeff(&node.dim)
845 Если (size[node.dim] < scalar_t(1e-9))
848   Записывает в node.bbox значение primitiveBoundingBox(node.range.first, node.range.second)
849   Завершает вызов без значения
854 Записывает в node.split значение (node.bbox.first[node.dim] + node.bbox.second[node.dim]) * scalar_t(0.5)
855 Объявляет — auto it = std::partition(indices.begin() + node.range.first, indices.begin() + node.range.second, [&](size_t i) { return meta[i].centroid[node.dim] < node.split; });
862 Объявляет — size_t splitIndex = it - indices.begin();
867 Объявляет — const size_t splitSize = splitIndex - node.range.first;
868 Если (splitSize == 0 || splitSize == numElements)
869   Записывает в splitIndex значение (node.range.second + node.range.first) / 2
873 Записывает в node.children.first значение nodes.size()
874 Вызывает nodes.emplace_back(node.range.first, splitIndex)
875 Вызывает splitNode(node.children.first)
877 Записывает в node.children.second значение nodes.size()
878 Вызывает nodes.emplace_back(splitIndex, node.range.second)
879 Вызывает splitNode(node.children.second)
882 Записывает в node.bbox.first значение nodes[node.children.first].bbox.first.cwiseMin(nodes[node.children.second].bbox.first)
883 Записывает в node.bbox.second значение nodes[node.children.first].bbox.second.cwiseMax(nodes[node.children.second].bbox.second)
```

<a id="sym-497514"></a>

## AABBTree::splitNode::__anon492931170202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 858 · function

```
AABBTree::splitNode::__anon492931170202(size_t i)
```

Лямбда AST · строки 858–860

```
857 Захват лямбды — [&]
859 Возвращает meta[i].centroid[node.dim] < node.split
```

<a id="sym-497515"></a>

## AABBTree::updateNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 887 · function

```
void AABBTree::updateNode(size_t index,int level,TaskThreadPool * threadPool)
```

AST · строки 887–918

```
889 Объявляет — auto& node = nodes[index];
892 Если (node.children.first == invalid)
894   Записывает в node.bbox значение primitiveBoundingBox(node.range.first, node.range.second)
895   Завершает вызов без значения
897 Иначе
899   Если (threadPool && level < 3)
901     Объявляет — TaskFutures futures;
902     Вызывает futures.Add(threadPool->AddTask([&]() { updateNode(node.children.first, level + 1, threadPool); }))
903     Вызывает futures.Add(threadPool->AddTask([&]() { updateNode(node.children.second, level + 1, threadPool); }))
904     Вызывает futures.Wait()
906   Иначе
908     Вызывает updateNode(node.children.first, level + 1, threadPool)
909     Вызывает updateNode(node.children.second, level + 1, threadPool)
914 Записывает в node.bbox.first значение nodes[node.children.first].bbox.first.cwiseMin(nodes[node.children.second].bbox.first)
915 Записывает в node.bbox.second значение nodes[node.children.first].bbox.second.cwiseMax(nodes[node.children.second].bbox.second)
917 Записывает в node.split значение (node.bbox.first[node.dim] + node.bbox.second[node.dim]) * scalar_t(0.5)
```

<a id="sym-497516"></a>

## AABBTree::updateNode::__anon492931170302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 902 · function

```
AABBTree::updateNode::__anon492931170302()
```

Лямбда AST · строки 902–902

```
902 Захват лямбды — [&]
902 Вызывает updateNode(node.children.first, level + 1, threadPool)
```

<a id="sym-497517"></a>

## AABBTree::updateNode::__anon492931170402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 903 · function

```
AABBTree::updateNode::__anon492931170402()
```

Лямбда AST · строки 903–903

```
903 Захват лямбды — [&]
903 Вызывает updateNode(node.children.second, level + 1, threadPool)
```

<a id="sym-497518"></a>

## AABBTree::centroidBoundingBox

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 920 · function

```
bbox_t AABBTree::centroidBoundingBox(const size_t start,const size_t end) const
```

AST · строки 920–934

```
922 Объявляет — point_t pmin = point_t::Constant(std::numeric_limits<scalar_t>::max());
923 Объявляет — point_t pmax = point_t::Constant(std::numeric_limits<scalar_t>::lowest());
926 Цикл — for (size_t i = start; i < end; i++)
928   Объявляет — const auto& p = meta[indices[i]].centroid;
929   Записывает в pmin значение pmin.cwiseMin(p)
930   Записывает в pmax значение pmax.cwiseMax(p)
933 Возвращает { pmin, pmax }
```

<a id="sym-497519"></a>

## AABBTree::primitiveBoundingBox

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 936 · function

```
bbox_t AABBTree::primitiveBoundingBox(const size_t start,const size_t end) const
```

AST · строки 936–953

```
938 Объявляет — point_t pmin = point_t::Constant(std::numeric_limits<scalar_t>::max());
939 Объявляет — point_t pmax = point_t::Constant(std::numeric_limits<scalar_t>::lowest());
942 Цикл — for (size_t i = start; i < end; i++)
944   Объявляет — const auto f = primitives.row(indices[i]);
945   Цикл — for (size_t d = 0; d < 3; d++)
947     Записывает в pmin значение pmin.cwiseMin(points.row(f[d]))
948     Записывает в pmax значение pmax.cwiseMax(points.row(f[d]))
952 Возвращает { pmin, pmax }
```

<a id="sym-497520"></a>

## NoCompatibility::NoCompatibility

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 21 · function

```
NoCompatibility::NoCompatibility()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-497521"></a>

## NoCompatibility::isCompatible

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 24 · function

```
bool NoCompatibility::isCompatible(const size_t) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-497522"></a>

## NormalCompatiblityFunction::NormalCompatiblityFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 40 · function

```
NormalCompatiblityFunction::NormalCompatiblityFunction(const Eigen::Ref<const data_t> & normals_)
```

AST · строки 40–41

```
40 Инициализирует — : normals(normals_)
41 Пустое тело функции.
```

<a id="sym-497523"></a>

## NormalCompatiblityFunction::isCompatible

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 43 · function

```
bool NormalCompatiblityFunction::isCompatible(const size_t index,const Eigen::Ref<const value_t> & normal,const scalar_t threshold) const
```

AST · строки 43–46

```
45 Возвращает normal.dot(normals.row(index)) > threshold
```

<a id="sym-497524"></a>

## KdTree::node_t::node_t

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 71 · function

```
KdTree::node_t::node_t(size_t start,size_t end)
```

AST · строки 71–73

```
72 Инициализирует — : range({ start, end })
73 Пустое тело функции.
```

<a id="sym-497525"></a>

## KdTree::KdTree

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 88 · function

```
KdTree::KdTree(const Eigen::Ref<const data_t> & points_,Types &&...args)
```

AST · строки 88–103

```
88 Инициализирует — : points(points_), numPoints(points.rows()), comp(args ...)
94 Вызывает indices.resize(numPoints)
95 Вызывает std::iota(indices.begin(), indices.end(), 0)
98 Вызывает nodes.reserve((numPoints / leafSize) * 4)
99 Вызывает nodes.emplace_back(0, indices.size())
102 Вызывает splitNode(0)
```

<a id="sym-497526"></a>

## KdTree::getReferencePoint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 105 · function

```
vector_t KdTree::getReferencePoint(const size_t index) const
```

Возвращает результат points.row с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает points.row(index)
```

<a id="sym-497527"></a>

## KdTree::getClosestPoint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 111 · function

```
std::pair<int64_t,scalar_t> KdTree::getClosestPoint(const Eigen::Ref<const vector_t> & point,const scalar_t & distance,Types &&...args) const
```

AST · строки 111–198

```
114 Объявляет — int64_t bestIndex = -1;
115 Объявляет — scalar_t bestDistance = distance * distance;
118 Объявляет — std::array<size_t, 200> stack;
119 Записывает в stack[0] значение 0
120 Объявляет — int stackIndex = 0;
122 Цикл с условием — while (stackIndex >= 0)
125   Объявляет — const node_t& node = nodes[stack[stackIndex]];
126   Операция — stackIndex--
129   Объявляет — scalar_t bbox_dist = 0.0;
130   Цикл — for (size_t d = 0; d < dimension; d++)
132     Если (point[d] < node.bbox.first[d])
134       Обновляет bbox_dist операцией += с (point[d] - node.bbox.first[d]) * (point[d] - node.bbox.first[d])
136     Если (point[d] > node.bbox.second[d])
138       Обновляет bbox_dist операцией += с (point[d] - node.bbox.second[d]) * (point[d] - node.bbox.second[d])
141   Если (bbox_dist > bestDistance)
143     Переходит к следующей итерации — continue;
147   Если (node.children.first == invalid)
149     Объявляет — const auto numElements = node.range.second - node.range.first;
150     Цикл — for (size_t i = 0; i < numElements; i++)
152       Объявляет — const scalar_t pointDistance = (node.data[i] - point).squaredNorm();
153       Если (pointDistance < bestDistance)
155         Объявляет — const auto index = indices[node.range.first + i];
156         Если (comp.isCompatible(index, args ...))
158           Записывает в bestIndex значение index
159           Записывает в bestDistance значение pointDistance
164   Иначе
167     Объявляет — const scalar_t d = point[node.dim] - node.split;
168     Если (d < scalar_t(0))
173       Если (d * d < bestDistance)
175         Операция — stackIndex++
176         Записывает в stack[stackIndex] значение node.children.second
178       Операция — stackIndex++
179       Записывает в stack[stackIndex] значение node.children.first
181     Иначе
186       Если (d * d < bestDistance)
188         Операция — stackIndex++
189         Записывает в stack[stackIndex] значение node.children.first
191       Операция — stackIndex++
192       Записывает в stack[stackIndex] значение node.children.second
197 Возвращает { bestIndex, bestDistance }
```

<a id="sym-497528"></a>

## KdTree::getPointsInRadius

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 201 · function

```
std::pair<std::vector<int64_t>,std::vector<scalar_t>> KdTree::getPointsInRadius(const Eigen::Ref<const vector_t> & point,const scalar_t & distance,Types &&...args) const
```

AST · строки 201–289

```
205 Объявляет — std::pair<std::vector<int64_t>, std::vector<scalar_t>> result;
206 Объявляет — const scalar_t squaredDistance = distance * distance;
209 Объявляет — std::array<size_t, 200> stack;
210 Записывает в stack[0] значение 0
211 Объявляет — int stackIndex = 0;
213 Цикл с условием — while (stackIndex >= 0)
216   Объявляет — const node_t& node = nodes[stack[stackIndex]];
217   Операция — stackIndex--
220   Объявляет — scalar_t bbox_dist = 0.0;
221   Цикл — for (size_t d = 0; d < dimension; d++)
223     Если (point[d] < node.bbox.first[d])
225       Обновляет bbox_dist операцией += с (point[d] - node.bbox.first[d]) * (point[d] - node.bbox.first[d])
227     Если (point[d] > node.bbox.second[d])
229       Обновляет bbox_dist операцией += с (point[d] - node.bbox.second[d]) * (point[d] - node.bbox.second[d])
232   Если (bbox_dist > squaredDistance)
234     Переходит к следующей итерации — continue;
238   Если (node.children.first == invalid)
240     Объявляет — const auto numElements = node.range.second - node.range.first;
241     Цикл — for (size_t i = 0; i < numElements; i++)
243       Объявляет — const scalar_t pointDistance = (node.data[i] - point).squaredNorm();
244       Если (pointDistance < squaredDistance)
246         Объявляет — const auto index = indices[node.range.first + i];
247         Если (comp.isCompatible(i, args ...))
249           Вызывает result.first.emplace_back(index)
250           Вызывает result.second.emplace_back(pointDistance)
255   Иначе
258     Объявляет — const scalar_t d = point[node.dim] - node.split;
259     Если (d < scalar_t(0))
264       Если (d * d < squaredDistance)
266         Операция — stackIndex++
267         Записывает в stack[stackIndex] значение node.children.second
269       Операция — stackIndex++
270       Записывает в stack[stackIndex] значение node.children.first
272     Иначе
277       Если (d * d < squaredDistance)
279         Операция — stackIndex++
280         Записывает в stack[stackIndex] значение node.children.first
282       Операция — stackIndex++
283       Записывает в stack[stackIndex] значение node.children.second
288 Возвращает result
```

<a id="sym-497529"></a>

## KdTree::Search

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 291 · function

```
void KdTree::Search(const scalar_t * qrs,int numPts,int * resultIndices,scalar_t * distances=nullptr,const scalar_t maxDistance=std::numeric_limits<scalar_t>::max ()) const
```

AST · строки 291–307

```
297 Цикл — for (int i = 0; i < numPts; i++)
299   Объявляет — auto [index, distance] = getClosestPoint(Eigen::Map<const Eigen::RowVector3<scalar_t>>(qrs + 3 * i), maxDistance);
301   Записывает в resultIndices[i] значение int(index)
302   Если (distances)
304     Записывает в distances[i] значение distance
```

<a id="sym-497530"></a>

## KdTree::Search

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 309 · function

```
Eigen::VectorXi KdTree::Search(const scalar_t * qrs,int numPts,const scalar_t maxDistance=std::numeric_limits<scalar_t>::max ()) const
```

AST · строки 309–314

```
311 Объявляет — Eigen::VectorXi resultIndices(numPts);
312 Вызывает Search(qrs, numPts, resultIndices.data(), nullptr, maxDistance)
313 Возвращает resultIndices
```

<a id="sym-497531"></a>

## KdTree::boundingBox

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 317 · function

```
bbox_t KdTree::boundingBox(const size_t start,const size_t end) const
```

AST · строки 317–331

```
319 Объявляет — vector_t pmin = vector_t::Constant(std::numeric_limits<scalar_t>::max());
320 Объявляет — vector_t pmax = vector_t::Constant(-std::numeric_limits<scalar_t>::max());
323 Цикл — for (size_t i = start; i < end; i++)
325   Объявляет — const auto& p = points.row(indices[i]);
326   Записывает в pmin значение pmin.cwiseMin(p)
327   Записывает в pmax значение pmax.cwiseMax(p)
330 Возвращает { pmin, pmax }
```

<a id="sym-497532"></a>

## KdTree::splitNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 333 · function

```
void KdTree::splitNode(size_t index)
```

AST · строки 333–385

```
336 Объявляет — auto& node = nodes[index];
339 Записывает в node.bbox значение boundingBox(node.range.first, node.range.second)
342 Объявляет — const auto numElements = node.range.second - node.range.first;
343 Если (numElements <= leafSize)
346   Цикл — for (size_t i = 0; i < numElements; i++)
348     Записывает в node.data[i] значение points.row(indices[node.range.first + i])
350   Завершает вызов без значения
354 Объявляет — const auto size = node.bbox.second - node.bbox.first;
355 Вызывает size.maxCoeff(&node.dim)
359 Записывает в node.split значение (node.bbox.first[node.dim] + node.bbox.second[node.dim]) * 0.5f
360 Объявляет — auto it = std::partition(indices.begin() + node.range.first, indices.begin() + node.range.second, [&](size_t i) { return points.row(i)[node.dim] < node.split; });
367 Объявляет — auto splitIndex = it - indices.begin();
369 Если (node.bbox.first[node.dim] == node.bbox.second[node.dim])
374   Записывает в splitIndex значение (node.range.second + node.range.first)/2
378 Записывает в node.children.first значение nodes.size()
379 Вызывает nodes.emplace_back(node.range.first, splitIndex)
380 Вызывает splitNode(node.children.first)
382 Записывает в node.children.second значение nodes.size()
383 Вызывает nodes.emplace_back(splitIndex, node.range.second)
384 Вызывает splitNode(node.children.second)
```

<a id="sym-497533"></a>

## KdTree::splitNode::__anon95e0ad400102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 363 · function

```
KdTree::splitNode::__anon95e0ad400102(size_t i)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [&]
364 Возвращает points.row(i)[node.dim] < node.split
```

<a id="sym-497534"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/CameraIO.h, строка 7 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0499.md#sym-498015)

<a id="sym-497535"></a>

## ReadPinholeModelJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/CameraIO.h, строка 31 · prototype

```
std::vector<CameraModelPinhole<T>> ReadPinholeModelJson(const std::string & filename)
```

[Разбор связанной реализации](symbols-0499.md#sym-498016)

Комментарий исходника

```
@brief Read Digital Humans Json camera file.
Read Digital Humans Json camera file format with no distortion model - pinhole cameras
(in the case of working with undistorted images, for example).
@param filename
String with file path.
```

<a id="sym-497536"></a>

## WriteOpenCvModelJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/CameraIO.h, строка 41 · prototype

```
void WriteOpenCvModelJson(const std::string & filename,const std::vector<CameraModelOpenCV<T>> & cameras)
```

[Разбор связанной реализации](symbols-0499.md#sym-498017)

Комментарий исходника

```
@brief Write Digital Humans Json camera file.
Write Digital Humans Json camera file format with OpenCV distortion as distortion
model (k1, k2, p1, p2, k3).
@param cameras
Vector of cameras with OpenCV distortion model.
```

<a id="sym-497537"></a>

## WritePinholeModelJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/CameraIO.h, строка 50 · prototype

```
void WritePinholeModelJson(const std::string & filename,const std::vector<CameraModelPinhole<T>> & cameras)
```

[Разбор связанной реализации](symbols-0499.md#sym-498018)

Комментарий исходника

```
@brief Write Digital Humans Json camera file.
Write Digital Humans Json camera file format with pinhole camera model.
@param cameras
Vector of cameras with pinhole camera model.
```

<a id="sym-497538"></a>

## ReadOpenCvModelXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/CameraIO.h, строка 60 · prototype

```
std::vector<CameraModelOpenCV<T>> ReadOpenCvModelXml(const std::string & filename)
```

[Разбор связанной реализации](symbols-0499.md#sym-498019)

Комментарий исходника

```
@brief Read Agisoft Metashape xml camera file.
Read Agisoft Metashape xml camera file format with OpenCV distortion as distortion
model (k1, k2, p1, p2, k3).
@param filename
String with file path.
```

<a id="sym-497539"></a>

## ReadPinholeModelXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/CameraIO.h, строка 69 · prototype

```
std::vector<CameraModelPinhole<T>> ReadPinholeModelXml(const std::string & filename)
```

[Разбор связанной реализации](symbols-0499.md#sym-498020)

Комментарий исходника

```
@brief Read Agisoft Metashape xml camera file.
Read Agisoft Metashape xml camera file format with as Pinhole camera model.
@param filename
String with file path.
```

<a id="sym-497540"></a>

## WriteOpenCvModelXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/CameraIO.h, строка 82 · prototype

```
void WriteOpenCvModelXml(const std::string & filename,const std::vector<CameraModelOpenCV<T>> & cameras)
```

[Разбор связанной реализации](symbols-0499.md#sym-498021)

<a id="sym-497541"></a>

## WritePinholeModelXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/CameraIO.h, строка 94 · prototype

```
void WritePinholeModelXml(const std::string & filename,const std::vector<CameraModelPinhole<T>> & cameras)
```

[Разбор связанной реализации](symbols-0499.md#sym-498022)

<a id="sym-497542"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 39 · function

```
JsonElement::JsonElement()
```

AST · строки 39–40

```
39 Инициализирует — : m_type(JsonType::Null), m_container()
39 Пустое тело функции.
```

<a id="sym-497543"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 42 · function

```
JsonElement::JsonElement(JsonType type)
```

AST · строки 42–49

```
42 Инициализирует — : m_type(type)
43 Если (IsArray())
44   Записывает в m_container значение std::vector<JsonElement>()
46 Если (IsObject())
47   Записывает в m_container значение std::map<std::string, JsonElement>()
```

<a id="sym-497544"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 51 · function

```
JsonElement::JsonElement(int value)
```

AST · строки 51–52

```
51 Инициализирует — : m_type(JsonType::Int), m_container(static_cast<int64_t>(value))
51 Пустое тело функции.
```

<a id="sym-497545"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 54 · function

```
JsonElement::JsonElement(int64_t value)
```

AST · строки 54–55

```
54 Инициализирует — : m_type(JsonType::Int), m_container(value)
54 Пустое тело функции.
```

<a id="sym-497546"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 57 · function

```
JsonElement::JsonElement(double value)
```

AST · строки 57–58

```
57 Инициализирует — : m_type(JsonType::Double), m_container(value)
57 Пустое тело функции.
```

<a id="sym-497547"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 60 · function

```
JsonElement::JsonElement(const std::string & str)
```

AST · строки 60–61

```
60 Инициализирует — : m_type(JsonType::String), m_container(str)
60 Пустое тело функции.
```

<a id="sym-497548"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 63 · function

```
JsonElement::JsonElement(const char * str)
```

AST · строки 63–64

```
63 Инициализирует — : m_type(JsonType::String), m_container(str)
63 Пустое тело функции.
```

<a id="sym-497549"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 66 · function

```
JsonElement::JsonElement(std::vector<JsonElement> && array)
```

AST · строки 66–67

```
66 Инициализирует — : m_type(JsonType::Array), m_container(std::move(array))
66 Пустое тело функции.
```

<a id="sym-497550"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 69 · function

```
JsonElement::JsonElement(std::map<std::string,JsonElement> && object)
```

AST · строки 69–71

```
69 Инициализирует — : m_type(JsonType::Object), m_container(std::move( object))
70 Пустое тело функции.
```

<a id="sym-497551"></a>

## JsonElement::Obj

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 73 · function

```
JsonElement JsonElement::Obj()
```

Возвращает результат JsonElement с аргументами std::map<std::string, JsonElement>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает JsonElement(std::map<std::string, JsonElement>{})
```

<a id="sym-497552"></a>

## JsonElement::Arr

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 74 · function

```
JsonElement JsonElement::Arr()
```

Возвращает результат JsonElement с аргументами std::vector<JsonElement>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает JsonElement(std::vector<JsonElement>{})
```

<a id="sym-497553"></a>

## JsonElement::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 77 · function

```
JsonElement & JsonElement::Set(const std::string & key,T value)
```

Границы Ctags · строки 77–80

```
78 Вызывает Insert(key, JsonElement(std::move(value)))
79 Возвращает *this
```

<a id="sym-497554"></a>

## JsonElement::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 82 · function

```
JsonElement && JsonElement::Set(const std::string & key,T value)
```

Границы Ctags · строки 82–85

```
83 Вызывает Insert(key, JsonElement(std::move(value)))
84 Возвращает std::move(*this)
```

<a id="sym-497555"></a>

## JsonElement::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 87 · function

```
JsonElement & JsonElement::Set(const std::string & key,JsonElement element)
```

Границы Ctags · строки 87–90

```
88 Вызывает Insert(key, std::move(element))
89 Возвращает *this
```

<a id="sym-497556"></a>

## JsonElement::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 91 · function

```
JsonElement && JsonElement::Set(const std::string & key,JsonElement element)
```

Границы Ctags · строки 91–94

```
92 Вызывает Insert(key, std::move(element))
93 Возвращает std::move(*this)
```

<a id="sym-497557"></a>

## JsonElement::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 97 · function

```
JsonElement & JsonElement::Add(T value)
```

Границы Ctags · строки 97–100

```
98 Вызывает Append(JsonElement(std::move(value)))
99 Возвращает *this
```

<a id="sym-497558"></a>

## JsonElement::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 102 · function

```
JsonElement && JsonElement::Add(T value)
```

Границы Ctags · строки 102–105

```
103 Вызывает Append(JsonElement(std::move(value)))
104 Возвращает std::move(*this)
```

<a id="sym-497559"></a>

## JsonElement::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 107 · function

```
JsonElement & JsonElement::Add(JsonElement element)
```

Границы Ctags · строки 107–110

```
108 Вызывает Append(std::move(element))
109 Возвращает *this
```

<a id="sym-497560"></a>

## JsonElement::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 111 · function

```
JsonElement && JsonElement::Add(JsonElement element)
```

Границы Ctags · строки 111–114

```
112 Вызывает Append(std::move(element))
113 Возвращает std::move(*this)
```

<a id="sym-497561"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 116 · function

```
JsonElement::JsonElement(bool value)
```

AST · строки 116–117

```
116 Инициализирует — : m_type(value ? JsonType::True : JsonType::False)
116 Пустое тело функции.
```

<a id="sym-497562"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 120 · function

```
JsonElement::JsonElement(const std::pair<T,T> & pair)
```

AST · строки 120–124

```
120 Инициализирует — : m_type(JsonType::Array)
121 Записывает в m_container значение std::vector<JsonElement>()
122 Вызывает Append(JsonElement(pair.first))
123 Вызывает Append(JsonElement(pair.second))
```

<a id="sym-497563"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 127 · function

```
JsonElement::JsonElement(const std::tuple<Types...> & tuple)
```

AST · строки 127–132

```
127 Инициализирует — : m_type(JsonType::Array)
128 Записывает в m_container значение std::vector<JsonElement>()
129 Вызывает std::apply([&](auto&&... arg) { (Append(JsonElement(arg)), ...); }, tuple)
```

<a id="sym-497564"></a>

## JsonElement::JsonElement::__anon3a53e79f0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 129 · function

```
JsonElement::JsonElement::__anon3a53e79f0102(auto&&... arg)
```

Лямбда AST · строки 129–131

```
129 Захват лямбды — [&]
130 Операция — (Append(JsonElement(arg)), ...)
```

<a id="sym-497565"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 135 · function

```
JsonElement::JsonElement(const std::vector<T> & vec)
```

AST · строки 135–140

```
135 Инициализирует — : m_type(JsonType::Array)
136 Записывает в m_container значение std::vector<JsonElement>()
137 Перебор — for (const T& item : vec)
138   Вызывает Append(JsonElement(item))
```

<a id="sym-497566"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 143 · function

```
JsonElement::JsonElement(const std::map<std::string,T> & map)
```

AST · строки 143–148

```
143 Инициализирует — : m_type(JsonType::Object)
144 Записывает в m_container значение std::map<std::string, JsonElement>()
145 Перебор — for (const auto& [key, item] : map)
146   Вызывает Insert(key, JsonElement(item))
```

<a id="sym-497567"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 150 · prototype

```
JsonElement::JsonElement(const JsonElement &)
```

Явное объявление · строки 150–150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-497568"></a>

## JsonElement::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 151 · prototype

```
JsonElement & JsonElement::operator =(const JsonElement &)
```

Явное объявление · строки 151–151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-497569"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 153 · function

```
JsonElement::JsonElement(JsonElement && other)
```

AST · строки 153–155

```
153 Инициализирует — : m_type(other.m_type), m_container(std::move(other.m_container))
154 Записывает в other.m_type значение JsonType::Null
```

<a id="sym-497570"></a>

## JsonElement::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 157 · function

```
JsonElement & JsonElement::operator =(JsonElement && other)
```

Границы Ctags · строки 157–164

```
158 Если (&other != this)
159   Записывает в m_type значение other.m_type
160   Записывает в m_container значение std::move(other.m_container)
161   Записывает в other.m_type значение JsonType::Null
163 Возвращает *this
```

<a id="sym-497571"></a>

## JsonElement::Type

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 166 · function

```
JsonType JsonElement::Type() const
```

AST · строки 166–168

```
167 Возвращает m_type
```

<a id="sym-497572"></a>

## JsonElement::IsNull

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 170 · function

```
bool JsonElement::IsNull() const
```

AST · строки 170–172

```
171 Возвращает (Type() == JsonType::Null)
```

<a id="sym-497573"></a>

## JsonElement::IsTrue

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 174 · function

```
bool JsonElement::IsTrue() const
```

AST · строки 174–176

```
175 Возвращает (Type() == JsonType::True)
```

<a id="sym-497574"></a>

## JsonElement::IsFalse

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 178 · function

```
bool JsonElement::IsFalse() const
```

AST · строки 178–180

```
179 Возвращает (Type() == JsonType::False)
```

<a id="sym-497575"></a>

## JsonElement::IsInt

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 182 · function

```
bool JsonElement::IsInt() const
```

AST · строки 182–184

```
183 Возвращает (Type() == JsonType::Int)
```

<a id="sym-497576"></a>

## JsonElement::IsDouble

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 186 · function

```
bool JsonElement::IsDouble() const
```

AST · строки 186–188

```
187 Возвращает (Type() == JsonType::Double)
```

<a id="sym-497577"></a>

## JsonElement::IsNumber

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 190 · function

```
bool JsonElement::IsNumber() const
```

AST · строки 190–192

```
191 Возвращает IsInt() || IsDouble()
```

<a id="sym-497578"></a>

## JsonElement::IsString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 194 · function

```
bool JsonElement::IsString() const
```

AST · строки 194–196

```
195 Возвращает Type() == JsonType::String
```

<a id="sym-497579"></a>

## JsonElement::IsArray

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 198 · function

```
bool JsonElement::IsArray() const
```

AST · строки 198–200

```
199 Возвращает Type() == JsonType::Array
```

<a id="sym-497580"></a>

## JsonElement::IsObject

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 202 · function

```
bool JsonElement::IsObject() const
```

AST · строки 202–204

```
203 Возвращает Type() == JsonType::Object
```

<a id="sym-497581"></a>

## JsonElement::Value

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 207 · function

```
T JsonElement::Value() const
```

AST · строки 207–209

```
208 Возвращает IsInt() ? T(std::get<int64_t>(m_container)) : T(std::get<double>(m_container))
```

<a id="sym-497582"></a>

## JsonElement::String

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 211 · function

```
std::string & JsonElement::String()
```

Границы Ctags · строки 211–211

```
211 Возвращает std::get<std::string>(m_container)
```

<a id="sym-497583"></a>

## JsonElement::String

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 212 · function

```
const std::string & JsonElement::String() const
```

Границы Ctags · строки 212–212

```
212 Возвращает std::get<std::string>(m_container)
```

<a id="sym-497584"></a>

## JsonElement::Array

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 214 · function

```
std::vector<JsonElement> & JsonElement::Array()
```

Границы Ctags · строки 214–214

```
214 Возвращает std::get<std::vector<JsonElement> >(m_container)
```

<a id="sym-497585"></a>

## JsonElement::Array

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 215 · function

```
const std::vector<JsonElement> & JsonElement::Array() const
```

Границы Ctags · строки 215–215

```
215 Возвращает std::get<std::vector<JsonElement> >(m_container)
```

<a id="sym-497586"></a>

## JsonElement::Object

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 217 · function

```
std::map<std::string,JsonElement> & JsonElement::Object()
```

Границы Ctags · строки 217–217

```
217 Возвращает std::get<std::map<std::string, JsonElement> >(m_container)
```

<a id="sym-497587"></a>

## JsonElement::Object

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 218 · function

```
const std::map<std::string,JsonElement> & JsonElement::Object() const
```

Границы Ctags · строки 218–218

```
218 Возвращает std::get<std::map<std::string, JsonElement> >(m_container)
```

<a id="sym-497588"></a>

## JsonElement::Boolean

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 220 · function

```
bool JsonElement::Boolean() const
```

AST · строки 220–227

```
221 Если (IsTrue())
222   Возвращает true
223 Иначе
223   Если (IsFalse())
224     Возвращает false
226 Вызывает CARBON_CRITICAL("json element does not represent a boolean value")
```

<a id="sym-497589"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 231 · function

```
T JsonElement::Get() const
```

AST · строки 231–233

```
232 Возвращает Get(typeHelper<T>())
```

<a id="sym-497590"></a>

## JsonElement::Size

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 235 · function

```
size_t JsonElement::Size() const
```

AST · строки 235–243

```
236 Если (IsArray())
237   Возвращает Array().size()
239 Если (IsObject())
240   Возвращает Object().size()
242 Вызывает CARBON_CRITICAL("only array and object have a size")
```

<a id="sym-497591"></a>

## JsonElement::operator []

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 245 · function

```
JsonElement & JsonElement::operator [](size_t index)
```

Границы Ctags · строки 245–253

```
246 Если (!IsArray())
247   Вызывает CARBON_CRITICAL("cannot index into json element as it is not an array")
249 Если (index >= Array().size())
250   Вызывает CARBON_CRITICAL("index out of bounds")
252 Возвращает Array()[index]
```

<a id="sym-497592"></a>

## JsonElement::operator []

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 255 · function

```
const JsonElement & JsonElement::operator [](size_t index) const
```

Границы Ctags · строки 255–263

```
256 Если (!IsArray())
257   Вызывает CARBON_CRITICAL("cannot index into json element as it is not an array")
259 Если (index >= Array().size())
260   Вызывает CARBON_CRITICAL("index out of bounds")
262 Возвращает Array()[index]
```

<a id="sym-497593"></a>

## JsonElement::Append

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 265 · function

```
void JsonElement::Append(JsonElement && element)
```

AST · строки 265–270

```
266 Если (!IsArray())
267   Вызывает CARBON_CRITICAL("can only append elements to an array")
269 Вызывает Array().emplace_back(std::move(element))
```

<a id="sym-497594"></a>

## JsonElement::Contains

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 272 · function

```
bool JsonElement::Contains(const std::string & key) const
```

AST · строки 272–274

```
273 Возвращает (Object().find(key) != Object().end())
```

<a id="sym-497595"></a>

## JsonElement::operator []

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 276 · function

```
const JsonElement & JsonElement::operator [](const std::string & key) const
```

Границы Ctags · строки 276–286

```
277 Если (!IsObject())
278   Вызывает CARBON_CRITICAL("cannot use key \"{}\" for json element as it is not an object", key)
280 Объявляет — auto it = Object().find(key);
281 Если (it != Object().end())
282   Возвращает it->second
283 Иначе
284   Вызывает CARBON_CRITICAL("no element with key \"{}\" in json object", key)
```

<a id="sym-497596"></a>

## JsonElement::operator []

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 288 · function

```
JsonElement & JsonElement::operator [](const std::string & key)
```

Границы Ctags · строки 288–298

```
289 Если (!IsObject())
290   Вызывает CARBON_CRITICAL("cannot use key \"{}\" for json element as it is not an object", key)
292 Объявляет — auto it = Object().find(key);
293 Если (it != Object().end())
294   Возвращает it->second
295 Иначе
296   Вызывает CARBON_CRITICAL("no element with key \"{}\" in json object", key)
```

<a id="sym-497597"></a>

## JsonElement::Map

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 300 · function

```
const std::map<std::string,JsonElement> & JsonElement::Map() const
```

Возвращает результат Object без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 300–302

```
301 Возвращает Object()
```

<a id="sym-497598"></a>

## JsonElement::Insert

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 304 · function

```
void JsonElement::Insert(const std::string & key,JsonElement && element)
```

AST · строки 304–309

```
305 Если (!IsObject())
306   Вызывает CARBON_CRITICAL("can only insert elements into an array")
308 Вызывает Object().try_emplace(key, std::move(element))
```

<a id="sym-497599"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 314 · prototype

```
T JsonElement::Get(typeHelper<T>) const
```

Комментарий исходника

```
! Generic Get function. B
```

<a id="sym-497600"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 318 · function

```
std::pair<S,T> JsonElement::Get(typeHelper<std::pair<S,T>>) const
```

AST · строки 318–326

```
319 Если (!IsArray())
320   Вызывает CARBON_CRITICAL("json element is not an array")
322 Если (Size() != 2)
323   Вызывает CARBON_CRITICAL("json element is not an array of size 2")
325 Возвращает {Array()[0].Get<S>(), Array()[1].Get<T>()}
```

<a id="sym-497601"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 330 · function

```
std::tuple<Types...> JsonElement::Get(typeHelper<std::tuple<Types...>>) const
```

AST · строки 330–344

```
331 Если (!IsArray())
332   Вызывает CARBON_CRITICAL("json element is not an array")
334 Если (Size() != std::tuple_size<std::tuple<Types ...> >::value)
335   Вызывает CARBON_CRITICAL("json element is not an array of size {}", std::tuple_size<std::tuple<Types ...> >::value)
338 Объявляет — std::tuple<Types ...> tupleOut;
339 Вызывает std::apply([&](auto&&... arg) { size_t i(0); ((arg = Array()[i++].Get<typename std::remove_reference<decltype(arg)>::type>()), ...); }, tupleOut)
343 Возвращает tupleOut
```

<a id="sym-497602"></a>

## JsonElement::Get::__anon3a53e79f0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 339 · function

```
JsonElement::Get::__anon3a53e79f0202(auto&&... arg)
```

Лямбда AST · строки 339–342

```
339 Захват лямбды — [&]
340 Объявляет — size_t i(0);
341 Операция — ((arg = Array()[i++].Get<typename std::remove_reference<decltype(arg)>::type>()), ...)
```

<a id="sym-497603"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 348 · function

```
std::vector<S> JsonElement::Get(typeHelper<std::vector<S>>) const
```

AST · строки 348–358

```
349 Если (!IsArray())
350   Вызывает CARBON_CRITICAL("json element is not an array")
352 Объявляет — std::vector<S> out;
353 Вызывает out.reserve(Size())
354 Перебор — for (const JsonElement& element : Array())
355   Вызывает out.push_back(element.template Get<S>())
357 Возвращает out
```

<a id="sym-497604"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 362 · function

```
std::map<std::string,S> JsonElement::Get(typeHelper<std::map<std::string,S>>) const
```

AST · строки 362–371

```
363 Если (!IsObject())
364   Вызывает CARBON_CRITICAL("json element is not an object")
366 Объявляет — std::map<std::string, S> out;
367 Перебор — for (const auto& [keyname, element] : Map())
368   Вызывает out.emplace(keyname, element.template Get<S>())
370 Возвращает out
```

<a id="sym-497605"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 379 · function

```
int JsonElement::Get(typeHelper<int>) const
```

Границы Ctags · строки 379–381

```
380 Возвращает Value<int>()
```

<a id="sym-497606"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 384 · function

```
int64_t JsonElement::Get(typeHelper<int64_t>) const
```

Границы Ctags · строки 384–386

```
385 Возвращает Value<int64_t>()
```

<a id="sym-497607"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 388 · function

```
size_t JsonElement::Get(typeHelper<size_t>) const
```

Границы Ctags · строки 388–390

```
389 Возвращает Value<size_t>()
```

<a id="sym-497608"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 392 · function

```
float JsonElement::Get(typeHelper<float>) const
```

Границы Ctags · строки 392–394

```
393 Возвращает Value<float>()
```

<a id="sym-497609"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 396 · function

```
double JsonElement::Get(typeHelper<double>) const
```

Границы Ctags · строки 396–398

```
397 Возвращает Value<double>()
```

<a id="sym-497610"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 400 · function

```
std::string JsonElement::Get(typeHelper<std::string>) const
```

Возвращает результат String без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 400–402

```
401 Возвращает String()
```

<a id="sym-497611"></a>

## ReadJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 404 · prototype

```
JsonElement ReadJson(const std::string & jsonString)
```

[Разбор связанной реализации](symbols-0499.md#sym-498042)

<a id="sym-497612"></a>

## WriteJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 407 · prototype

```
std::string WriteJson(const JsonElement & json,int tabs=-1)
```

[Разбор связанной реализации](symbols-0499.md#sym-498046)

Комментарий исходника

```
! Write @p json to string. Set @p tabs to 0 or positive to pretty print with tabs and newlines.
```

<a id="sym-497613"></a>

## WriteJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 410 · prototype

```
void WriteJson(std::ostream & stream,const JsonElement & element,int tabs=-1)
```

[Разбор связанной реализации](symbols-0499.md#sym-498045)

Комментарий исходника

```
! Write @p json to @p stream. Set @p tabs to 0 or positive to pretty print with tabs and newlines.
```

<a id="sym-497614"></a>

## DeepCopy

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/JsonIO.h, строка 412 · function

```
JsonElement DeepCopy(const JsonElement & src)
```

AST · строки 412–412

```
412 Возвращает ReadJson(WriteJson(src))
```

<a id="sym-497615"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 19 · prototype

```
CARBON_NAMESPACE_BEGIN(CARBON_NPY_NAMESPACE)
```

[Разбор связанной реализации](symbols-0499.md#sym-498047)

<a id="sym-497616"></a>

## NPYHeader::DataTypeSize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 29 · prototype

```
int NPYHeader::DataTypeSize() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498052)

<a id="sym-497617"></a>

## NPYHeader::IsType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 31 · function

```
bool NPYHeader::IsType()
```

AST · строки 31–31

```
31 Возвращает m_dataType == NpyTypeName<T>()
```

<a id="sym-497618"></a>

## SaveNPYRaw

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 34 · prototype

```
void SaveNPYRaw(std::ostream & out,const NPYHeader & header,const uint8_t * data,size_t dataSize)
```

[Разбор связанной реализации](symbols-0499.md#sym-498054)

<a id="sym-497619"></a>

## SaveNPY

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 36 · function

```
void SaveNPY(std::ostream & out,const NPYHeader & header,const std::vector<T> & data)
```

AST · строки 36–39

```
38 Вызывает SaveNPYRaw(out, header, (const uint8_t*)data.data(), sizeof(T) * data.size())
```

<a id="sym-497620"></a>

## SaveNPY

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 40 · function

```
void SaveNPY(const std::string & filename,const NPYHeader & header,const std::vector<T> & data)
```

AST · строки 40–44

```
42 Объявляет — std::ofstream out(filename, std::ios::binary);
43 Вызывает SaveNPY(out, header, data)
```

<a id="sym-497621"></a>

## SaveMatrixAsNpy

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 47 · function

```
void SaveMatrixAsNpy(std::ostream & out,const Eigen::Matrix<T,R,C,MatrixOrder> & matrix)
```

AST · строки 47–54

```
49 Объявляет — NPYHeader vertices_header;
50 Записывает в vertices_header.m_dataType значение NpyTypeName<T>()
51 Записывает в vertices_header.m_shape значение { int(matrix.rows()), int(matrix.cols()) }
52 Записывает в vertices_header.m_fortranOrder значение (MatrixOrder == Eigen::ColMajor) ? true : false
53 Вызывает SaveNPYRaw(out, vertices_header, (const uint8_t*)matrix.data(), sizeof(T) * matrix.size())
```

<a id="sym-497622"></a>

## SaveMatrixAsNpy

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 57 · function

```
void SaveMatrixAsNpy(const std::string & filename,const Eigen::Matrix<T,R,C,MatrixOrder> & matrix)
```

AST · строки 57–67

```
59 Объявляет — constexpr size_t kFileIoBufferSize = 256 * 1024;
60 Объявляет — std::vector<char> buffer(kFileIoBufferSize);
62 Объявляет — std::ofstream out(filename, std::ios::binary);
63 Вызывает out.rdbuf()->pubsetbuf(buffer.data(), buffer.size())
64 Вызывает SaveMatrixAsNpy(out, matrix)
65 Вызывает out.close()
```

<a id="sym-497623"></a>

## LoadNPYRawHeader

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 69 · prototype

```
void LoadNPYRawHeader(const std::vector<char> & htxt,NPYHeader & header)
```

[Разбор связанной реализации](symbols-0499.md#sym-498055)

<a id="sym-497624"></a>

## LoadNPYRawHeader

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 70 · prototype

```
void LoadNPYRawHeader(std::istream & in,NPYHeader & header)
```

[Разбор связанной реализации](symbols-0499.md#sym-498056)

<a id="sym-497625"></a>

## LoadNPYRawData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 71 · prototype

```
void LoadNPYRawData(std::istream & in,const NPYHeader & header,std::vector<uint8_t> & data)
```

[Разбор связанной реализации](symbols-0499.md#sym-498057)

<a id="sym-497626"></a>

## LoadNPYRaw

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 72 · prototype

```
void LoadNPYRaw(std::istream & in,NPYHeader & header,std::vector<uint8_t> & data)
```

[Разбор связанной реализации](symbols-0499.md#sym-498058)

<a id="sym-497627"></a>

## LoadNPYRawHeader

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 74 · prototype

```
void LoadNPYRawHeader(FILE * pFile,NPYHeader & header)
```

[Разбор связанной реализации](symbols-0499.md#sym-498059)

<a id="sym-497628"></a>

## LoadNPYRawData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 75 · prototype

```
void LoadNPYRawData(FILE * pFile,const NPYHeader & header,std::vector<uint8_t> & data)
```

[Разбор связанной реализации](symbols-0499.md#sym-498060)

<a id="sym-497629"></a>

## LoadNPY

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 78 · function

```
void LoadNPY(std::istream & in,NPYHeader & header,std::vector<T> & data)
```

AST · строки 78–88

```
80 Объявляет — std::vector<uint8_t> rawData;
81 Вызывает LoadNPYRaw(in, header, rawData)
82 Если (!header.IsType<T>())
84   Вызывает CARBON_CRITICAL("Incorrect type T: npy contains {}, but {} was requested.", header.m_dataType, NpyTypeName<T>())
86 Вызывает data.resize(rawData.size() / sizeof(T))
87 Вызывает std::memcpy(data.data(), rawData.data(), rawData.size())
```

<a id="sym-497630"></a>

## LoadNPY

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 91 · function

```
void LoadNPY(const std::string & filename,NPYHeader & header,std::vector<T> & data)
```

AST · строки 91–95

```
93 Объявляет — std::ifstream in(filename, std::ios::binary);
94 Вызывает LoadNPY(in, header, data)
```

<a id="sym-497631"></a>

## LoadMatrixFromNpy

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 98 · function

```
void LoadMatrixFromNpy(std::istream & in,Eigen::Matrix<T,R,C,MatrixOrder> & matrix)
```

AST · строки 98–149

```
100 Объявляет — NPYHeader header;
101 Вызывает LoadNPYRawHeader(in, header)
103 Объявляет — const int rows = header.m_shape[0];
104 Объявляет — int cols = 1;
105 Если (header.m_shape.size() > 1)
107   Записывает в cols значение header.m_shape[1]
109 Если (R >= 0)
111   Если (rows != R)
113     Вызывает CARBON_CRITICAL("Npy error: number of rows expected to be {}, but got {}", R, rows)
116 Если (C >= 0)
118   Если (cols != C)
120     Вызывает CARBON_CRITICAL("Npy error: number of cols expected to be {}, but got {}", C, cols)
124 Если (!header.IsType<T>())
126   Вызывает CARBON_CRITICAL("Incorrect type T: npy contains {}, but {} was requested.", header.m_dataType, NpyTypeName<T>())
129 Вызывает matrix.resize(rows, cols)
131 Если ((header.m_fortranOrder && MatrixOrder == Eigen::ColMajor) || (!header.m_fortranOrder && MatrixOrder == Eigen::RowMajor))
134   Вызывает in.read((char*)matrix.data(), rows * cols * sizeof(T))
136 Иначе
136   Если (header.m_fortranOrder)
138     Объявляет — Eigen::Matrix<T, -1, -1> tmpMatrix(rows, cols);
139     Вызывает in.read((char*)tmpMatrix.data(), rows * cols * sizeof(T))
140     Записывает в matrix значение tmpMatrix
142   Иначе
144     Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> tmpMatrix(rows, cols);
145     Вызывает in.read((char*)tmpMatrix.data(), rows * cols * sizeof(T))
146     Записывает в matrix значение tmpMatrix
148 Если (!in)
148   Вызывает CARBON_CRITICAL("Failed to read matrix from npy")
```

<a id="sym-497632"></a>

## LoadMatrixFromNpy

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 153 · function

```
void LoadMatrixFromNpy(FILE * pFile,Eigen::Matrix<T,R,C,MatrixOrder> & matrix)
```

AST · строки 153–203

```
155 Объявляет — NPYHeader header;
156 Вызывает LoadNPYRawHeader(pFile, header)
158 Объявляет — const int rows = header.m_shape[0];
159 Объявляет — int cols = 1;
160 Если (header.m_shape.size() > 1)
162   Записывает в cols значение header.m_shape[1]
164 Если (R >= 0)
166   Если (rows != R)
168     Вызывает CARBON_CRITICAL("Npy error: number of rows expected to be {}, but got {}", R, rows)
171 Если (C >= 0)
173   Если (cols != C)
175     Вызывает CARBON_CRITICAL("Npy error: number of cols expected to be {}, but got {}", C, cols)
179 Если (!header.IsType<T>())
181   Вызывает CARBON_CRITICAL("Incorrect type T: npy contains {}, but {} was requested.", header.m_dataType, NpyTypeName<T>())
184 Вызывает matrix.resize(rows, cols)
186 Если ((header.m_fortranOrder && MatrixOrder == Eigen::ColMajor) || (!header.m_fortranOrder && MatrixOrder == Eigen::RowMajor))
189   Если (fread((char*)matrix.data(), 1, rows * cols * sizeof(T), pFile) != (size_t)rows * cols * sizeof(T))
191     Вызывает CARBON_CRITICAL("Failed to read matrix from npy")
194 Иначе
196   Объявляет — Eigen::Matrix<T, -1, -1, MatrixOrder == Eigen::RowMajor ? Eigen::ColMajor : Eigen::RowMajor> tmpMatrix(rows, cols);
197   Если (fread((char*)tmpMatrix.data(), 1, rows * cols * sizeof(T), pFile) != (size_t)rows * cols * sizeof(T))
199     Вызывает CARBON_CRITICAL("Failed to read matrix from npy")
201   Записывает в matrix значение tmpMatrix
```

<a id="sym-497633"></a>

## LoadMatrixFromNpy

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 206 · function

```
void LoadMatrixFromNpy(const std::string & filename,Eigen::Matrix<T,R,C,MatrixOrder> & matrix)
```

Текст тела в диапазоне Ctags · строки 206–218

```
208 Строка реализации — FILE* pFile = nullptr;
209 Директива препроцессора — #ifdef _MSC_VER
210 Условие в исходнике — if (fopen_s(&pFile, filename.c_str(), "rb") == 0 && pFile != nullptr) {
211 Директива препроцессора — #else
212 Строка реализации — pFile = fopen(filename.c_str(), "rb");
213 Условие в исходнике — if (pFile) {
214 Директива препроцессора — #endif
215 Строка реализации — LoadMatrixFromNpy(pFile, matrix);
216 Строка реализации — fclose(pFile);
```

<a id="sym-497634"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/Utils.h, строка 8 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-497635"></a>

## ReadFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/Utils.h, строка 23 · prototype

```
std::string ReadFile(const std::string & filename)
```

[Разбор связанной реализации](symbols-0499.md#sym-498063)

Комментарий исходника

```
@brief Reads all data in @p filename and returns it as std::string.
@return std::string with all data in the file.
@throw std::runtime_error if the file cannot be opened.
```

<a id="sym-497636"></a>

## FileExists

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/Utils.h, строка 30 · prototype

```
bool FileExists(const std::string & filename)
```

[Разбор связанной реализации](symbols-0499.md#sym-498062)

Комментарий исходника

```
@brief Check if the @p filename exists.
@return bool indicating if the file exists. False if filename is greater than max filename length.
@throw std::filesystem::filesystem_error upon error.
```

<a id="sym-497637"></a>

## WriteFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/Utils.h, строка 36 · prototype

```
void WriteFile(const std::string & filename,const std::string & data)
```

[Разбор связанной реализации](symbols-0499.md#sym-498064)

Комментарий исходника

```
@brief Writes @p data to file @p filename.
@throw std::runtime_error if the file could not be written.
```

<a id="sym-497638"></a>

## ThrowReadFileErrorWithInfo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/Utils.h, строка 42 · prototype

```
void ThrowReadFileErrorWithInfo(const std::string & filename)
```

[Разбор связанной реализации](symbols-0499.md#sym-498065)

Комментарий исходника

```
@brief Throw file reading error with troubleshooting information if the file reading fails  
@throw std::runtime_error if the file cannot be opened.
```

<a id="sym-497639"></a>

## GetUsername

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/Utils.h, строка 47 · prototype

```
std::string GetUsername()
```

[Разбор связанной реализации](symbols-0499.md#sym-498066)

Комментарий исходника

```
@return The username as read from the environment.
```

<a id="sym-497640"></a>

## XMLElement::XMLElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/XmlIO.h, строка 22 · function

```
XMLElement::XMLElement(const std::string & name)
```

AST · строки 22–23

```
22 Инициализирует — : m_name(name)
22 Пустое тело функции.
```

<a id="sym-497641"></a>

## XMLElement::AddChild

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/XmlIO.h, строка 26 · function

```
XMLElement & XMLElement::AddChild(const std::string & childName)
```

Границы Ctags · строки 26–29

```
27 Вызывает m_children.emplace_back(std::make_unique<XMLElement>(childName))
28 Возвращает *m_children.back()
```

<a id="sym-497642"></a>

## XMLElement::Name

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/XmlIO.h, строка 31 · function

```
const std::string & XMLElement::Name() const
```

Границы Ctags · строки 31–33

```
32 Возвращает m_name
```

<a id="sym-497643"></a>

## XMLElement::SetText

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/XmlIO.h, строка 35 · function

```
void XMLElement::SetText(const std::string & text)
```

Выполняет присваивание m_text из text. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–37

```
36 Записывает в m_text значение text
```

<a id="sym-497644"></a>

## XMLElement::Text

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/XmlIO.h, строка 39 · function

```
const std::string & XMLElement::Text() const
```

Границы Ctags · строки 39–41

```
40 Возвращает m_text
```

<a id="sym-497645"></a>

## XMLElement::AddAttribute

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/XmlIO.h, строка 43 · function

```
void XMLElement::AddAttribute(const std::string & attributeName,const std::string & attributeValue)
```

AST · строки 43–45

```
44 Записывает в m_attributes[attributeName] значение attributeValue
```

<a id="sym-497646"></a>

## XMLElement::Attribute

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/XmlIO.h, строка 47 · function

```
const std::string & XMLElement::Attribute(const std::string & attributeName) const
```

Границы Ctags · строки 47–54

```
48 Объявляет — auto it = m_attributes.find(attributeName);
49 Если (it != m_attributes.end())
50   Возвращает it->second
51 Иначе
52   Вызывает CARBON_CRITICAL("no attribute {} in element {}", attributeName, m_name)
```

<a id="sym-497647"></a>

## XMLElement::Attributes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/XmlIO.h, строка 56 · function

```
const std::map<std::string,std::string> & XMLElement::Attributes() const
```

Границы Ctags · строки 56–58

```
57 Возвращает m_attributes
```

<a id="sym-497648"></a>

## XMLElement::Children

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/XmlIO.h, строка 60 · function

```
const std::vector<std::unique_ptr<XMLElement>> & XMLElement::Children() const
```

Границы Ctags · строки 60–62

```
61 Возвращает m_children
```

<a id="sym-497649"></a>

## XMLElement::ChildrenWithName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/XmlIO.h, строка 65 · function

```
std::vector<XMLElement * > XMLElement::ChildrenWithName(const std::string & childName)
```

AST · строки 65–73

```
66 Объявляет — std::vector<XMLElement*> elements;
67 Перебор — for (const auto& child : m_children)
68   Если (child->Name() == childName)
69     Вызывает elements.push_back(child.get())
72 Возвращает elements
```

<a id="sym-497650"></a>

## XMLElement::UniqueChild

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/XmlIO.h, строка 81 · function

```
XMLElement * XMLElement::UniqueChild(const std::string & childName)
```

AST · строки 81–91

```
82 Объявляет — std::vector<XMLElement*> allChildren = ChildrenWithName(childName);
83 Если (allChildren.size() == 1)
84   Возвращает allChildren[0]
86 Если (failIfNotUnique)
87   Вызывает CARBON_CRITICAL("{} is not a single child of {}", childName, m_name)
88 Иначе
89   Возвращает nullptr
```

<a id="sym-497651"></a>

## WriteXML

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/XmlIO.h, строка 102 · prototype

```
void WriteXML(std::ostream & out,const XMLElement & element)
```

[Разбор связанной реализации](symbols-0499.md#sym-498110)

Комментарий исходника

```
! Writes the XML element to @p output
```

<a id="sym-497652"></a>

## WriteXML

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/XmlIO.h, строка 105 · prototype

```
std::string WriteXML(const XMLElement & element)
```

[Разбор связанной реализации](symbols-0499.md#sym-498111)

Комментарий исходника

```
! Writes the XML element to std::string.
```

<a id="sym-497653"></a>

## ReadXML

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/io/XmlIO.h, строка 108 · prototype

```
XMLElement ReadXML(const std::string & xmlData)
```

[Разбор связанной реализации](symbols-0499.md#sym-498117)

Комментарий исходника

```
! Reads XML data from @p xmlData and @returns it as XMLElemen.
```

<a id="sym-497654"></a>

## SimdTypeBase::Alignment

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 16 · function

```
int SimdTypeBase::Alignment()
```

AST · строки 16–16

```
16 Возвращает sizeof(T) * C
```

<a id="sym-497655"></a>

## SimdTypeBase::Size

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 17 · function

```
int SimdTypeBase::Size()
```

AST · строки 17–17

```
17 Возвращает C
```

<a id="sym-497656"></a>

## SimdTypeBase::Pad

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 18 · function

```
int SimdTypeBase::Pad(int n)
```

AST · строки 18–18

```
18 Возвращает (n % Size()) ? (n + Size() - (n % Size())) : n
```

<a id="sym-497657"></a>

## Abs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 24 · prototype

```
_SimdType<T,C> Abs(const _SimdType<T,C> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-497658"></a>

## Min

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 25 · prototype

```
_SimdType<T,C> Min(const _SimdType<T,C> & value1,const _SimdType<T,C> & value2)
```

Реализация для этой записи пока не установлена.

<a id="sym-497659"></a>

## Max

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 26 · prototype

```
_SimdType<T,C> Max(const _SimdType<T,C> & value1,const _SimdType<T,C> & value2)
```

Реализация для этой записи пока не установлена.

<a id="sym-497660"></a>

## Sqrt

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 27 · prototype

```
_SimdType<T,C> Sqrt(const _SimdType<T,C> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-497661"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 33 · function

```
_SimdType::_SimdType(bool value)
```

AST · строки 33–33

```
33 Инициализирует — : vec(value)
33 Пустое тело функции.
```

<a id="sym-497662"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 34 · function

```
void _SimdType::StoreAligned(int * ptr) const
```

AST · строки 34–34

```
34 Записывает в ptr[0] значение int(vec)
```

<a id="sym-497663"></a>

## _SimdType::Any

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 35 · function

```
bool _SimdType::Any() const
```

AST · строки 35–35

```
35 Возвращает vec
```

<a id="sym-497664"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 42 · prototype

```
_SimdType::_SimdType()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497665"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 43 · function

```
_SimdType::_SimdType(int value)
```

AST · строки 43–43

```
43 Инициализирует — : vec(value)
43 Пустое тело функции.
```

<a id="sym-497666"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 44 · prototype

```
_SimdType::_SimdType(const _SimdType & other)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497667"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 45 · prototype

```
_SimdType & _SimdType::operator =(const _SimdType & other)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497668"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 46 · prototype

```
_SimdType::_SimdType(_SimdType && vec)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497669"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 47 · prototype

```
_SimdType & _SimdType::operator =(_SimdType && other)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497670"></a>

## _SimdType::~_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 48 · prototype

```
_SimdType::~_SimdType()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497671"></a>

## _SimdType::Zero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 50 · function

```
_SimdType _SimdType::Zero()
```

Возвращает результат _SimdType с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает _SimdType(0)
```

<a id="sym-497672"></a>

## _SimdType::SetZero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 51 · function

```
void _SimdType::SetZero()
```

Выполняет присваивание vec из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в vec значение 0
```

<a id="sym-497673"></a>

## _SimdType::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 52 · function

```
void _SimdType::Set(int value)
```

Выполняет присваивание vec из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в vec значение value
```

<a id="sym-497674"></a>

## _SimdType::LoadAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 53 · function

```
void _SimdType::LoadAligned(const int * ptr)
```

AST · строки 53–53

```
53 Записывает в vec значение ptr[0]
```

<a id="sym-497675"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 54 · function

```
void _SimdType::StoreAligned(int * ptr) const
```

AST · строки 54–54

```
54 Записывает в *ptr значение vec
```

<a id="sym-497676"></a>

## _SimdType::operator +

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 55 · function

```
_SimdType _SimdType::operator +(const _SimdType & other) const
```

AST · строки 55–55

```
55 Возвращает _SimdType{ vec + other.vec }
```

<a id="sym-497677"></a>

## _SimdType::operator -

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 56 · function

```
_SimdType _SimdType::operator -(const _SimdType & other) const
```

AST · строки 56–56

```
56 Возвращает _SimdType{ vec - other.vec }
```

<a id="sym-497678"></a>

## _SimdType::operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 57 · function

```
_SimdType _SimdType::operator *(const _SimdType & other) const
```

AST · строки 57–57

```
57 Возвращает _SimdType{ vec * other.vec }
```

<a id="sym-497679"></a>

## _SimdType::operator /

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 58 · function

```
_SimdType _SimdType::operator /(const _SimdType & other) const
```

AST · строки 58–58

```
58 Возвращает _SimdType{ vec / other.vec }
```

<a id="sym-497680"></a>

## _SimdType::operator +=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 59 · function

```
_SimdType & _SimdType::operator +=(const _SimdType & other)
```

Границы Ctags · строки 59–59

```
59 Обновляет vec операцией += с other.vec
59 Возвращает *this
```

<a id="sym-497681"></a>

## _SimdType::operator -=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 60 · function

```
_SimdType & _SimdType::operator -=(const _SimdType & other)
```

Границы Ctags · строки 60–60

```
60 Обновляет vec операцией -= с other.vec
60 Возвращает *this
```

<a id="sym-497682"></a>

## _SimdType::operator *=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 61 · function

```
_SimdType & _SimdType::operator *=(const _SimdType & other)
```

Границы Ctags · строки 61–61

```
61 Обновляет vec операцией *= с other.vec
61 Возвращает *this
```

<a id="sym-497683"></a>

## _SimdType::operator /=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 62 · function

```
_SimdType & _SimdType::operator /=(const _SimdType & other)
```

Границы Ctags · строки 62–62

```
62 Обновляет vec операцией /= с other.vec
62 Возвращает *this
```

<a id="sym-497684"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 65 · prototype

```
_SimdType<S,1> _SimdType::ValueCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-497685"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 68 · prototype

```
_SimdType<S,1> _SimdType::BitwiseCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-497686"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 76 · prototype

```
_SimdType::_SimdType()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497687"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 77 · function

```
_SimdType::_SimdType(float value)
```

AST · строки 77–77

```
77 Инициализирует — : vec(value)
77 Пустое тело функции.
```

<a id="sym-497688"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 78 · prototype

```
_SimdType::_SimdType(const _SimdType & other)
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497689"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 79 · prototype

```
_SimdType & _SimdType::operator =(const _SimdType & other)
```

Явное объявление · строки 79–79

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497690"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 80 · prototype

```
_SimdType::_SimdType(_SimdType && vec)
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497691"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 81 · prototype

```
_SimdType & _SimdType::operator =(_SimdType && other)
```

Явное объявление · строки 81–81

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497692"></a>

## _SimdType::~_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 82 · prototype

```
_SimdType::~_SimdType()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497693"></a>

## _SimdType::Zero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 84 · function

```
_SimdType _SimdType::Zero()
```

AST · строки 84–84

```
84 Возвращает _SimdType{ 0.0f }
```

<a id="sym-497694"></a>

## _SimdType::SetZero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 85 · function

```
void _SimdType::SetZero()
```

Выполняет присваивание vec из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в vec значение 0.0f
```

<a id="sym-497695"></a>

## _SimdType::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 86 · function

```
void _SimdType::Set(float value)
```

Выполняет присваивание vec из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в vec значение value
```

<a id="sym-497696"></a>

## _SimdType::LoadAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 87 · function

```
void _SimdType::LoadAligned(const float * ptr)
```

AST · строки 87–87

```
87 Записывает в vec значение *ptr
```

<a id="sym-497697"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 88 · function

```
void _SimdType::StoreAligned(float * ptr) const
```

AST · строки 88–88

```
88 Записывает в *ptr значение vec
```

<a id="sym-497698"></a>

## _SimdType::operator +

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 89 · function

```
_SimdType _SimdType::operator +(const _SimdType & other) const
```

Возвращает результат _SimdType с аргументами vec + other.vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает _SimdType(vec + other.vec)
```

<a id="sym-497699"></a>

## _SimdType::operator -

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 90 · function

```
_SimdType _SimdType::operator -(const _SimdType & other) const
```

Возвращает результат _SimdType с аргументами vec - other.vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает _SimdType(vec - other.vec)
```

<a id="sym-497700"></a>

## _SimdType::operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 91 · function

```
_SimdType _SimdType::operator *(const _SimdType & other) const
```

Возвращает результат _SimdType с аргументами vec * other.vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает _SimdType(vec * other.vec)
```

<a id="sym-497701"></a>

## _SimdType::operator /

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 92 · function

```
_SimdType _SimdType::operator /(const _SimdType & other) const
```

Возвращает результат _SimdType с аргументами vec / other.vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает _SimdType(vec / other.vec)
```

<a id="sym-497702"></a>

## _SimdType::operator +=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 93 · function

```
_SimdType & _SimdType::operator +=(const _SimdType & other)
```

Границы Ctags · строки 93–93

```
93 Обновляет vec операцией += с other.vec
93 Возвращает *this
```

<a id="sym-497703"></a>

## _SimdType::operator -=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 94 · function

```
_SimdType & _SimdType::operator -=(const _SimdType & other)
```

Границы Ctags · строки 94–94

```
94 Обновляет vec операцией -= с other.vec
94 Возвращает *this
```

<a id="sym-497704"></a>

## _SimdType::operator *=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 95 · function

```
_SimdType & _SimdType::operator *=(const _SimdType & other)
```

Границы Ctags · строки 95–95

```
95 Обновляет vec операцией *= с other.vec
95 Возвращает *this
```

<a id="sym-497705"></a>

## _SimdType::operator /=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 96 · function

```
_SimdType & _SimdType::operator /=(const _SimdType & other)
```

Границы Ctags · строки 96–96

```
96 Обновляет vec операцией /= с other.vec
96 Возвращает *this
```

<a id="sym-497706"></a>

## _SimdType::Reciprocal

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 97 · function

```
_SimdType _SimdType::Reciprocal() const
```

AST · строки 97–97

```
97 Возвращает _SimdType{ 1.0f / vec }
```

<a id="sym-497707"></a>

## _SimdType::HorizontalSum

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 98 · function

```
float _SimdType::HorizontalSum() const
```

AST · строки 98–98

```
98 Возвращает vec
```

<a id="sym-497708"></a>

## _SimdType::Square

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 99 · function

```
_SimdType _SimdType::Square() const
```

AST · строки 99–99

```
99 Возвращает _SimdType{ vec * vec }
```

<a id="sym-497709"></a>

## _SimdType::ConditionalMove

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 100 · function

```
_SimdType<float,1> _SimdType::ConditionalMove(const _SimdType<bool,1> & mask) const
```

AST · строки 100–103

```
102 Возвращает mask.vec ? _SimdType<float, 1>{ vec } : _SimdType<float, 1>(0.0f)
```

<a id="sym-497710"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 106 · prototype

```
_SimdType<S,1> _SimdType::ValueCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-497711"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 109 · prototype

```
_SimdType<S,1> _SimdType::BitwiseCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-497712"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 112 · function

```
_SimdType<float,1> _SimdType::ValueCast() const
```

Границы Ctags · строки 112–112

```
112 Возвращает _SimdType<float, 1>{ static_cast<float>(vec) }
```

<a id="sym-497713"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 113 · function

```
_SimdType<int,1> _SimdType::ValueCast() const
```

Границы Ctags · строки 113–113

```
113 Возвращает _SimdType<int, 1>{ static_cast<int>(vec) }
```

<a id="sym-497714"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 119 · function

```
_SimdType<float,1> _SimdType::BitwiseCast() const
```

Границы Ctags · строки 119–119

```
119 Возвращает _SimdType<float, 1>{ *(reinterpret_cast<const float*>(&vec)) }
```

<a id="sym-497715"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 120 · function

```
_SimdType<int,1> _SimdType::BitwiseCast() const
```

Границы Ctags · строки 120–120

```
120 Возвращает _SimdType<int, 1>{ *(reinterpret_cast<const int*>(&vec)) }
```

<a id="sym-497716"></a>

## operator &&

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 125 · function

```
_SimdType<bool,1> operator &&(const _SimdType<bool,1> & a,const _SimdType<bool,1> & b)
```

AST · строки 125–125

```
125 Возвращает _SimdType<bool, 1>{ a.vec && b.vec }
```

<a id="sym-497717"></a>

## operator ||

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 126 · function

```
_SimdType<bool,1> operator ||(const _SimdType<bool,1> & a,const _SimdType<bool,1> & b)
```

AST · строки 126–126

```
126 Возвращает _SimdType<bool, 1>{ a.vec || b.vec }
```

<a id="sym-497718"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 128 · function

```
_SimdType<bool,1> operator ==(const _SimdType<T,1> & a,const _SimdType<T,1> & b)
```

AST · строки 128–128

```
128 Возвращает _SimdType<bool, 1>{ a.vec == b.vec }
```

<a id="sym-497719"></a>

## operator !=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 129 · function

```
_SimdType<bool,1> operator !=(const _SimdType<T,1> & a,const _SimdType<T,1> & b)
```

AST · строки 129–129

```
129 Возвращает _SimdType<bool, 1>{ a.vec != b.vec }
```

<a id="sym-497720"></a>

## operator <=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 130 · function

```
_SimdType<bool,1> operator <=(const _SimdType<T,1> & a,const _SimdType<T,1> & b)
```

AST · строки 130–130

```
130 Возвращает _SimdType<bool, 1>{ a.vec <= b.vec }
```

<a id="sym-497721"></a>

## operator <

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 131 · function

```
_SimdType<bool,1> operator <(const _SimdType<T,1> & a,const _SimdType<T,1> & b)
```

AST · строки 131–131

```
131 Возвращает _SimdType<bool, 1>{ a.vec < b.vec }
```

<a id="sym-497722"></a>

## operator >

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 132 · function

```
_SimdType<bool,1> operator >(const _SimdType<T,1> & a,const _SimdType<T,1> & b)
```

AST · строки 132–132

```
132 Возвращает _SimdType<bool, 1>{ a.vec > b.vec }
```

<a id="sym-497723"></a>

## Abs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 134 · function

```
_SimdType<float,1> Abs(const _SimdType<float,1> & value)
```

AST · строки 134–134

```
134 Возвращает _SimdType<float, 1>{ std::abs(value.vec) }
```

<a id="sym-497724"></a>

## Min

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 135 · function

```
_SimdType<float,1> Min(const _SimdType<float,1> & value1,const _SimdType<float,1> & value2)
```

AST · строки 135–140

```
137 Возвращает _SimdType<float, 1>{ std::min( value1.vec, value2.vec) }
```

<a id="sym-497725"></a>

## Max

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 142 · function

```
_SimdType<float,1> Max(const _SimdType<float,1> & value1,const _SimdType<float,1> & value2)
```

AST · строки 142–147

```
144 Возвращает _SimdType<float, 1>{ std::max( value1.vec, value2.vec) }
```

<a id="sym-497726"></a>

## Sqrt

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 149 · function

```
_SimdType<float,1> Sqrt(const _SimdType<float,1> & value)
```

AST · строки 149–149

```
149 Возвращает _SimdType<float, 1>{ std::sqrt(value.vec) }
```

<a id="sym-497727"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 158 · function

```
_SimdType::_SimdType(simde__m128i && vec)
```

AST · строки 158–158

```
158 Инициализирует — : vec(vec)
158 Пустое тело функции.
```

<a id="sym-497728"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 159 · function

```
void _SimdType::StoreAligned(int * ptr) const
```

AST · строки 159–159

```
159 Вызывает simde_mm_store_si128((simde__m128i*)ptr, vec)
```

<a id="sym-497729"></a>

## _SimdType::Any

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 160 · function

```
bool _SimdType::Any() const
```

AST · строки 160–160

```
160 Возвращает static_cast<bool>(simde_mm_movemask_ps(simde_mm_castsi128_ps(vec)))
```

<a id="sym-497730"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 168 · prototype

```
_SimdType::_SimdType()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497731"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 169 · function

```
_SimdType::_SimdType(simde__m128i && vec)
```

AST · строки 169–169

```
169 Инициализирует — : vec(vec)
169 Пустое тело функции.
```

<a id="sym-497732"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 170 · function

```
_SimdType::_SimdType(int value)
```

AST · строки 170–170

```
170 Инициализирует — : vec(simde_mm_set1_epi32(value))
170 Пустое тело функции.
```

<a id="sym-497733"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 171 · prototype

```
_SimdType::_SimdType(const _SimdType & other)
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497734"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 172 · prototype

```
_SimdType & _SimdType::operator =(const _SimdType & other)
```

Явное объявление · строки 172–172

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497735"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 173 · prototype

```
_SimdType::_SimdType(_SimdType && vec)
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497736"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 174 · prototype

```
_SimdType & _SimdType::operator =(_SimdType && other)
```

Явное объявление · строки 174–174

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497737"></a>

## _SimdType::~_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 175 · prototype

```
_SimdType::~_SimdType()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497738"></a>

## _SimdType::Zero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 177 · function

```
_SimdType _SimdType::Zero()
```

AST · строки 177–177

```
177 Возвращает { simde_mm_setzero_si128() }
```

<a id="sym-497739"></a>

## _SimdType::SetZero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 178 · function

```
void _SimdType::SetZero()
```

AST · строки 178–178

```
178 Записывает в vec значение simde_mm_setzero_si128()
```

<a id="sym-497740"></a>

## _SimdType::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 179 · function

```
void _SimdType::Set(int value)
```

AST · строки 179–179

```
179 Записывает в vec значение simde_mm_set1_epi32 (value)
```

<a id="sym-497741"></a>

## _SimdType::LoadAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 180 · function

```
void _SimdType::LoadAligned(const int * ptr)
```

AST · строки 180–180

```
180 Записывает в vec значение simde_mm_load_si128((const simde__m128i*)ptr)
```

<a id="sym-497742"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 181 · function

```
void _SimdType::StoreAligned(int * ptr) const
```

AST · строки 181–181

```
181 Вызывает simde_mm_store_si128((simde__m128i*)ptr, vec)
```

<a id="sym-497743"></a>

## _SimdType::operator +

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 182 · function

```
_SimdType _SimdType::operator +(const _SimdType & other) const
```

AST · строки 182–182

```
182 Возвращает { simde_mm_add_epi32(vec, other.vec) }
```

<a id="sym-497744"></a>

## _SimdType::operator -

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 183 · function

```
_SimdType _SimdType::operator -(const _SimdType & other) const
```

AST · строки 183–183

```
183 Возвращает { simde_mm_sub_epi32(vec, other.vec) }
```

<a id="sym-497745"></a>

## _SimdType::operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 184 · function

```
_SimdType _SimdType::operator *(const _SimdType & other) const
```

AST · строки 184–184

```
184 Возвращает { mul_epi32_sse2(vec, other.vec) }
```

<a id="sym-497746"></a>

## _SimdType::operator +=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 186 · function

```
_SimdType & _SimdType::operator +=(const _SimdType & other)
```

Границы Ctags · строки 186–186

```
186 Записывает в vec значение simde_mm_add_epi32(vec, other.vec)
186 Возвращает *this
```

<a id="sym-497747"></a>

## _SimdType::operator -=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 187 · function

```
_SimdType & _SimdType::operator -=(const _SimdType & other)
```

Границы Ctags · строки 187–187

```
187 Записывает в vec значение simde_mm_sub_epi32(vec, other.vec)
187 Возвращает *this
```

<a id="sym-497748"></a>

## _SimdType::operator *=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 188 · function

```
_SimdType & _SimdType::operator *=(const _SimdType & other)
```

Границы Ctags · строки 188–188

```
188 Записывает в vec значение mul_epi32_sse2(vec, other.vec)
188 Возвращает *this
```

<a id="sym-497749"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 192 · prototype

```
_SimdType<S,4> _SimdType::ValueCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-497750"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 195 · prototype

```
_SimdType<S,4> _SimdType::BitwiseCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-497751"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 203 · prototype

```
_SimdType::_SimdType()
```

Явное объявление · строки 203–203

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497752"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 204 · function

```
_SimdType::_SimdType(simde__m128 && vec)
```

AST · строки 204–204

```
204 Инициализирует — : vec(vec)
204 Пустое тело функции.
```

<a id="sym-497753"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 205 · function

```
_SimdType::_SimdType(float value)
```

AST · строки 205–205

```
205 Инициализирует — : vec(simde_mm_set1_ps(value))
205 Пустое тело функции.
```

<a id="sym-497754"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 206 · prototype

```
_SimdType::_SimdType(const _SimdType & other)
```

Явное объявление · строки 206–206

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497755"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 207 · prototype

```
_SimdType & _SimdType::operator =(const _SimdType & other)
```

Явное объявление · строки 207–207

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497756"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 208 · prototype

```
_SimdType::_SimdType(_SimdType && vec)
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497757"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 209 · prototype

```
_SimdType & _SimdType::operator =(_SimdType && other)
```

Явное объявление · строки 209–209

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497758"></a>

## _SimdType::~_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 210 · prototype

```
_SimdType::~_SimdType()
```

Явное объявление · строки 210–210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497759"></a>

## _SimdType::Zero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 212 · function

```
_SimdType _SimdType::Zero()
```

AST · строки 212–212

```
212 Возвращает { simde_mm_setzero_ps() }
```

<a id="sym-497760"></a>

## _SimdType::SetZero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 213 · function

```
void _SimdType::SetZero()
```

AST · строки 213–213

```
213 Записывает в vec значение simde_mm_setzero_ps()
```

<a id="sym-497761"></a>

## _SimdType::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 214 · function

```
void _SimdType::Set(float value)
```

AST · строки 214–214

```
214 Записывает в vec значение simde_mm_set1_ps(value)
```

<a id="sym-497762"></a>

## _SimdType::LoadAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 215 · function

```
void _SimdType::LoadAligned(const float * ptr)
```

AST · строки 215–215

```
215 Записывает в vec значение simde_mm_load_ps(ptr)
```

<a id="sym-497763"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 216 · function

```
void _SimdType::StoreAligned(float * ptr) const
```

Передаёт управление simde_mm_store_ps с аргументами ptr, vec. Сам вызов записан как отдельная инструкция.

AST · строки 216–216

```
216 Вызывает simde_mm_store_ps(ptr, vec)
```

<a id="sym-497764"></a>

## _SimdType::operator +

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 217 · function

```
_SimdType _SimdType::operator +(const _SimdType & other) const
```

AST · строки 217–217

```
217 Возвращает { simde_mm_add_ps(vec, other.vec) }
```

<a id="sym-497765"></a>

## _SimdType::operator -

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 218 · function

```
_SimdType _SimdType::operator -(const _SimdType & other) const
```

AST · строки 218–218

```
218 Возвращает { simde_mm_sub_ps(vec, other.vec) }
```

<a id="sym-497766"></a>

## _SimdType::operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 219 · function

```
_SimdType _SimdType::operator *(const _SimdType & other) const
```

AST · строки 219–219

```
219 Возвращает { simde_mm_mul_ps(vec, other.vec) }
```

<a id="sym-497767"></a>

## _SimdType::operator /

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 220 · function

```
_SimdType _SimdType::operator /(const _SimdType & other) const
```

AST · строки 220–220

```
220 Возвращает { simde_mm_div_ps(vec, other.vec) }
```

<a id="sym-497768"></a>

## _SimdType::operator +=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 221 · function

```
_SimdType & _SimdType::operator +=(const _SimdType & other)
```

Границы Ctags · строки 221–221

```
221 Записывает в vec значение simde_mm_add_ps(vec, other.vec)
221 Возвращает *this
```

<a id="sym-497769"></a>

## _SimdType::operator -=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 222 · function

```
_SimdType & _SimdType::operator -=(const _SimdType & other)
```

Границы Ctags · строки 222–222

```
222 Записывает в vec значение simde_mm_sub_ps(vec, other.vec)
222 Возвращает *this
```

<a id="sym-497770"></a>

## _SimdType::operator *=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 223 · function

```
_SimdType & _SimdType::operator *=(const _SimdType & other)
```

Границы Ctags · строки 223–223

```
223 Записывает в vec значение simde_mm_mul_ps(vec, other.vec)
223 Возвращает *this
```

<a id="sym-497771"></a>

## _SimdType::operator /=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 224 · function

```
_SimdType & _SimdType::operator /=(const _SimdType & other)
```

Границы Ctags · строки 224–224

```
224 Записывает в vec значение simde_mm_div_ps(vec, other.vec)
224 Возвращает *this
```

<a id="sym-497772"></a>

## _SimdType::Reciprocal

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 225 · function

```
_SimdType _SimdType::Reciprocal() const
```

AST · строки 225–225

```
225 Возвращает { simde_mm_rcp_ps(vec) }
```

<a id="sym-497773"></a>

## _SimdType::HorizontalSum

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 226 · function

```
float _SimdType::HorizontalSum() const
```

Возвращает результат TITAN_NAMESPACE::HorizontalSum с аргументами vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает TITAN_NAMESPACE::HorizontalSum(vec)
```

<a id="sym-497774"></a>

## _SimdType::Square

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 227 · function

```
_SimdType _SimdType::Square() const
```

Возвращает результат simde_mm_mul_ps с аргументами vec, vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает simde_mm_mul_ps(vec, vec)
```

<a id="sym-497775"></a>

## _SimdType::ConditionalMove

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 228 · function

```
_SimdType<float,4> _SimdType::ConditionalMove(const _SimdType<bool,4> & mask) const
```

AST · строки 228–228

```
228 Возвращает { simde_mm_and_ps(simde_mm_castsi128_ps(mask.vec), vec) }
```

<a id="sym-497776"></a>

## _SimdType::Abs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 229 · function

```
_SimdType<float,4> _SimdType::Abs() const
```

AST · строки 229–229

```
229 Возвращает _SimdType<float, 4>{ simde_mm_max_ps(simde_mm_sub_ps(simde_mm_setzero_ps(), vec), vec) }
```

<a id="sym-497777"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 232 · prototype

```
_SimdType<S,4> _SimdType::ValueCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-497778"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 235 · prototype

```
_SimdType<S,4> _SimdType::BitwiseCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-497779"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 239 · function

```
_SimdType<float,4> _SimdType::ValueCast() const
```

Границы Ctags · строки 239–239

```
239 Возвращает _SimdType<float, 4>{ simde_mm_cvtepi32_ps(vec) }
```

<a id="sym-497780"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 240 · function

```
_SimdType<int,4> _SimdType::ValueCast() const
```

Границы Ctags · строки 240–244

```
243 Возвращает _SimdType<int, 4>{ simde_mm_cvtps_epi32(((*this) - _SimdType(0.5f)).vec) }
```

<a id="sym-497781"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 246 · function

```
_SimdType<float,4> _SimdType::BitwiseCast() const
```

Границы Ctags · строки 246–246

```
246 Возвращает _SimdType<float, 4>{ simde_mm_castsi128_ps(vec) }
```

<a id="sym-497782"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 247 · function

```
_SimdType<int,4> _SimdType::BitwiseCast() const
```

Границы Ctags · строки 247–247

```
247 Возвращает _SimdType<int, 4>{ simde_mm_castps_si128(vec) }
```

<a id="sym-497783"></a>

## operator &&

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 249 · function

```
_SimdType<bool,4> operator &&(const _SimdType<bool,4> & a,const _SimdType<bool,4> & b)
```

AST · строки 249–249

```
249 Возвращает { simde_mm_and_si128(a.vec, b.vec) }
```

<a id="sym-497784"></a>

## operator ||

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 250 · function

```
_SimdType<bool,4> operator ||(const _SimdType<bool,4> & a,const _SimdType<bool,4> & b)
```

AST · строки 250–250

```
250 Возвращает { simde_mm_or_si128(a.vec, b.vec) }
```

<a id="sym-497785"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 252 · function

```
_SimdType<bool,4> operator ==(const _SimdType<int,4> & a,const _SimdType<int,4> & b)
```

AST · строки 252–252

```
252 Возвращает _SimdType<bool, 4>{ simde_mm_cmpeq_epi32(a.vec, b.vec) }
```

<a id="sym-497786"></a>

## operator >

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 253 · function

```
_SimdType<bool,4> operator >(const _SimdType<int,4> & a,const _SimdType<int,4> & b)
```

AST · строки 253–253

```
253 Возвращает _SimdType<bool, 4>{ simde_mm_cmpgt_epi32(a.vec, b.vec) }
```

<a id="sym-497787"></a>

## operator <=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 254 · function

```
_SimdType<bool,4> operator <=(const _SimdType<int,4> & a,const _SimdType<int,4> & b)
```

AST · строки 254–254

```
254 Возвращает (b > a) || (a == b)
```

<a id="sym-497788"></a>

## operator <

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 255 · function

```
_SimdType<bool,4> operator <(const _SimdType<int,4> & a,const _SimdType<int,4> & b)
```

AST · строки 255–255

```
255 Возвращает (b > a)
```

<a id="sym-497789"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 257 · function

```
_SimdType<bool,4> operator ==(const _SimdType<float,4> & a,const _SimdType<float,4> & b)
```

AST · строки 257–259

```
258 Возвращает _SimdType<bool, 4>{ simde_mm_castps_si128(simde_mm_cmpeq_ps(a.vec, b.vec)) }
```

<a id="sym-497790"></a>

## operator !=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 260 · function

```
_SimdType<bool,4> operator !=(const _SimdType<float,4> & a,const _SimdType<float,4> & b)
```

AST · строки 260–262

```
261 Возвращает _SimdType<bool, 4>{ simde_mm_castps_si128(simde_mm_cmpneq_ps(a.vec, b.vec)) }
```

<a id="sym-497791"></a>

## operator <=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 263 · function

```
_SimdType<bool,4> operator <=(const _SimdType<float,4> & a,const _SimdType<float,4> & b)
```

AST · строки 263–265

```
264 Возвращает _SimdType<bool, 4>{ simde_mm_castps_si128(simde_mm_cmple_ps(a.vec, b.vec)) }
```

<a id="sym-497792"></a>

## operator <

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 266 · function

```
_SimdType<bool,4> operator <(const _SimdType<float,4> & a,const _SimdType<float,4> & b)
```

AST · строки 266–268

```
267 Возвращает _SimdType<bool, 4>{ simde_mm_castps_si128(simde_mm_cmplt_ps(a.vec, b.vec)) }
```

<a id="sym-497793"></a>

## operator >

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 269 · function

```
_SimdType<bool,4> operator >(const _SimdType<float,4> & a,const _SimdType<float,4> & b)
```

AST · строки 269–271

```
270 Возвращает _SimdType<bool, 4>{ simde_mm_castps_si128(simde_mm_cmpgt_ps(a.vec, b.vec)) }
```

<a id="sym-497794"></a>

## Abs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 273 · function

```
_SimdType<float,4> Abs(const _SimdType<float,4> & value)
```

Возвращает результат value.Abs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает value.Abs()
```

<a id="sym-497795"></a>

## Min

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 274 · function

```
_SimdType<float,4> Min(const _SimdType<float,4> & value1,const _SimdType<float,4> & value2)
```

AST · строки 274–279

```
276 Возвращает _SimdType<float, 4>{ simde_mm_min_ps( value1.vec, value2.vec) }
```

<a id="sym-497796"></a>

## Max

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 281 · function

```
_SimdType<float,4> Max(const _SimdType<float,4> & value1,const _SimdType<float,4> & value2)
```

AST · строки 281–286

```
283 Возвращает _SimdType<float, 4>{ simde_mm_max_ps( value1.vec, value2.vec) }
```

<a id="sym-497797"></a>

## Sqrt

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 288 · function

```
_SimdType<float,4> Sqrt(const _SimdType<float,4> & value)
```

AST · строки 288–288

```
288 Возвращает _SimdType<float, 4>{ simde_mm_sqrt_ps(value.vec) }
```

<a id="sym-497798"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 298 · function

```
_SimdType::_SimdType(simde__m256i && vec)
```

AST · строки 298–298

```
298 Инициализирует — : vec(vec)
298 Пустое тело функции.
```

<a id="sym-497799"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 299 · function

```
void _SimdType::StoreAligned(int * ptr) const
```

AST · строки 299–299

```
299 Вызывает simde_mm256_store_si256((simde__m256i*)ptr, vec)
```

<a id="sym-497800"></a>

## _SimdType::Any

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 300 · function

```
bool _SimdType::Any() const
```

AST · строки 300–300

```
300 Возвращает simde_mm256_movemask_ps(simde_mm256_castsi256_ps(vec))
```

<a id="sym-497801"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 308 · prototype

```
_SimdType::_SimdType()
```

Явное объявление · строки 308–308

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497802"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 309 · function

```
_SimdType::_SimdType(simde__m256i && vec)
```

AST · строки 309–309

```
309 Инициализирует — : vec(vec)
309 Пустое тело функции.
```

<a id="sym-497803"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 310 · function

```
_SimdType::_SimdType(int value)
```

AST · строки 310–310

```
310 Инициализирует — : vec(simde_mm256_set1_epi32(value))
310 Пустое тело функции.
```

<a id="sym-497804"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 311 · prototype

```
_SimdType::_SimdType(const _SimdType & other)
```

Явное объявление · строки 311–311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497805"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 312 · prototype

```
_SimdType & _SimdType::operator =(const _SimdType & other)
```

Явное объявление · строки 312–312

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497806"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 313 · prototype

```
_SimdType::_SimdType(_SimdType && vec)
```

Явное объявление · строки 313–313

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497807"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 314 · prototype

```
_SimdType & _SimdType::operator =(_SimdType && other)
```

Явное объявление · строки 314–314

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497808"></a>

## _SimdType::~_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 315 · prototype

```
_SimdType::~_SimdType()
```

Явное объявление · строки 315–315

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497809"></a>

## _SimdType::Zero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 317 · function

```
_SimdType _SimdType::Zero()
```

AST · строки 317–317

```
317 Возвращает { simde_mm256_setzero_si256() }
```

<a id="sym-497810"></a>

## _SimdType::SetZero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 318 · function

```
void _SimdType::SetZero()
```

AST · строки 318–318

```
318 Записывает в vec значение simde_mm256_setzero_si256()
```

<a id="sym-497811"></a>

## _SimdType::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 319 · function

```
void _SimdType::Set(int value)
```

AST · строки 319–319

```
319 Записывает в vec значение simde_mm256_set1_epi32 (value)
```

<a id="sym-497812"></a>

## _SimdType::LoadAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 320 · function

```
void _SimdType::LoadAligned(const int * ptr)
```

AST · строки 320–320

```
320 Записывает в vec значение simde_mm256_load_si256((const simde__m256i*)ptr)
```

<a id="sym-497813"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 321 · function

```
void _SimdType::StoreAligned(int * ptr) const
```

AST · строки 321–321

```
321 Вызывает simde_mm256_store_si256((simde__m256i*)ptr, vec)
```

<a id="sym-497814"></a>

## _SimdType::operator +

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 322 · function

```
_SimdType _SimdType::operator +(const _SimdType & other) const
```

AST · строки 322–322

```
322 Возвращает { simde_mm256_add_epi32(vec, other.vec) }
```

<a id="sym-497815"></a>

## _SimdType::operator -

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 323 · function

```
_SimdType _SimdType::operator -(const _SimdType & other) const
```

AST · строки 323–323

```
323 Возвращает { simde_mm256_sub_epi32(vec, other.vec) }
```

<a id="sym-497816"></a>

## _SimdType::operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 324 · function

```
_SimdType _SimdType::operator *(const _SimdType & other) const
```

AST · строки 324–324

```
324 Возвращает { simde_mm256_mullo_epi32(vec, other.vec) }
```

<a id="sym-497817"></a>

## _SimdType::operator +=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 326 · function

```
_SimdType & _SimdType::operator +=(const _SimdType & other)
```

Границы Ctags · строки 326–326

```
326 Записывает в vec значение simde_mm256_add_epi32(vec, other.vec)
326 Возвращает *this
```

<a id="sym-497818"></a>

## _SimdType::operator -=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 327 · function

```
_SimdType & _SimdType::operator -=(const _SimdType & other)
```

Границы Ctags · строки 327–327

```
327 Записывает в vec значение simde_mm256_sub_epi32(vec, other.vec)
327 Возвращает *this
```

<a id="sym-497819"></a>

## _SimdType::operator *=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 328 · function

```
_SimdType & _SimdType::operator *=(const _SimdType & other)
```

Границы Ctags · строки 328–328

```
328 Записывает в vec значение simde_mm256_mullo_epi32(vec, other.vec)
328 Возвращает *this
```

<a id="sym-497820"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 332 · prototype

```
_SimdType<S,8> _SimdType::ValueCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-497821"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 335 · prototype

```
_SimdType<S,8> _SimdType::BitwiseCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-497822"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 343 · prototype

```
_SimdType::_SimdType()
```

Явное объявление · строки 343–343

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497823"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 344 · function

```
_SimdType::_SimdType(simde__m256 && vec)
```

AST · строки 344–344

```
344 Инициализирует — : vec(vec)
344 Пустое тело функции.
```

<a id="sym-497824"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 345 · function

```
_SimdType::_SimdType(float value)
```

AST · строки 345–345

```
345 Инициализирует — : vec(simde_mm256_set1_ps(value))
345 Пустое тело функции.
```

<a id="sym-497825"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 346 · prototype

```
_SimdType::_SimdType(const _SimdType & other)
```

Явное объявление · строки 346–346

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497826"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 347 · prototype

```
_SimdType & _SimdType::operator =(const _SimdType & other)
```

Явное объявление · строки 347–347

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497827"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 348 · prototype

```
_SimdType::_SimdType(_SimdType && vec)
```

Явное объявление · строки 348–348

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497828"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 349 · prototype

```
_SimdType & _SimdType::operator =(_SimdType && other)
```

Явное объявление · строки 349–349

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497829"></a>

## _SimdType::~_SimdType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 350 · prototype

```
_SimdType::~_SimdType()
```

Явное объявление · строки 350–350

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497830"></a>

## _SimdType::Zero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 352 · function

```
_SimdType _SimdType::Zero()
```

AST · строки 352–352

```
352 Возвращает { simde_mm256_setzero_ps() }
```

<a id="sym-497831"></a>

## _SimdType::SetZero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 353 · function

```
void _SimdType::SetZero()
```

AST · строки 353–353

```
353 Записывает в vec значение simde_mm256_setzero_ps()
```

<a id="sym-497832"></a>

## _SimdType::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 354 · function

```
void _SimdType::Set(float value)
```

AST · строки 354–354

```
354 Записывает в vec значение simde_mm256_set1_ps(value)
```

<a id="sym-497833"></a>

## _SimdType::LoadAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 355 · function

```
void _SimdType::LoadAligned(const float * ptr)
```

AST · строки 355–355

```
355 Записывает в vec значение simde_mm256_load_ps(ptr)
```

<a id="sym-497834"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 356 · function

```
void _SimdType::StoreAligned(float * ptr) const
```

Передаёт управление simde_mm256_store_ps с аргументами ptr, vec. Сам вызов записан как отдельная инструкция.

AST · строки 356–356

```
356 Вызывает simde_mm256_store_ps(ptr, vec)
```

<a id="sym-497835"></a>

## _SimdType::operator +

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 357 · function

```
_SimdType _SimdType::operator +(const _SimdType & other) const
```

AST · строки 357–357

```
357 Возвращает { simde_mm256_add_ps(vec, other.vec) }
```

<a id="sym-497836"></a>

## _SimdType::operator -

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 358 · function

```
_SimdType _SimdType::operator -(const _SimdType & other) const
```

AST · строки 358–358

```
358 Возвращает { simde_mm256_sub_ps(vec, other.vec) }
```

<a id="sym-497837"></a>

## _SimdType::operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 359 · function

```
_SimdType _SimdType::operator *(const _SimdType & other) const
```

AST · строки 359–359

```
359 Возвращает { simde_mm256_mul_ps(vec, other.vec) }
```

<a id="sym-497838"></a>

## _SimdType::operator /

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 360 · function

```
_SimdType _SimdType::operator /(const _SimdType & other) const
```

AST · строки 360–360

```
360 Возвращает { simde_mm256_div_ps(vec, other.vec) }
```

<a id="sym-497839"></a>

## _SimdType::operator +=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 361 · function

```
_SimdType & _SimdType::operator +=(const _SimdType & other)
```

Границы Ctags · строки 361–361

```
361 Записывает в vec значение simde_mm256_add_ps(vec, other.vec)
361 Возвращает *this
```

<a id="sym-497840"></a>

## _SimdType::operator -=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 362 · function

```
_SimdType & _SimdType::operator -=(const _SimdType & other)
```

Границы Ctags · строки 362–362

```
362 Записывает в vec значение simde_mm256_sub_ps(vec, other.vec)
362 Возвращает *this
```

<a id="sym-497841"></a>

## _SimdType::operator *=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 363 · function

```
_SimdType & _SimdType::operator *=(const _SimdType & other)
```

Границы Ctags · строки 363–363

```
363 Записывает в vec значение simde_mm256_mul_ps(vec, other.vec)
363 Возвращает *this
```

<a id="sym-497842"></a>

## _SimdType::operator /=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 364 · function

```
_SimdType & _SimdType::operator /=(const _SimdType & other)
```

Границы Ctags · строки 364–364

```
364 Записывает в vec значение simde_mm256_div_ps(vec, other.vec)
364 Возвращает *this
```

<a id="sym-497843"></a>

## _SimdType::Reciprocal

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 365 · function

```
_SimdType _SimdType::Reciprocal() const
```

AST · строки 365–365

```
365 Возвращает { simde_mm256_rcp_ps(vec) }
```

<a id="sym-497844"></a>

## _SimdType::HorizontalSum

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 366 · function

```
float _SimdType::HorizontalSum() const
```

Возвращает результат TITAN_NAMESPACE::HorizontalSum с аргументами vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–366

```
366 Возвращает TITAN_NAMESPACE::HorizontalSum(vec)
```

<a id="sym-497845"></a>

## _SimdType::Square

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 367 · function

```
_SimdType _SimdType::Square() const
```

Возвращает результат simde_mm256_mul_ps с аргументами vec, vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–367

```
367 Возвращает simde_mm256_mul_ps(vec, vec)
```

<a id="sym-497846"></a>

## _SimdType::ConditionalMove

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 368 · function

```
_SimdType<float,8> _SimdType::ConditionalMove(const _SimdType<bool,8> & mask) const
```

AST · строки 368–368

```
368 Возвращает { simde_mm256_and_ps(simde_mm256_castsi256_ps(mask.vec), vec) }
```

<a id="sym-497847"></a>

## _SimdType::Abs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 369 · function

```
_SimdType<float,8> _SimdType::Abs() const
```

AST · строки 369–369

```
369 Возвращает _SimdType<float, 8>{simde_mm256_max_ps( simde_mm256_sub_ps(simde_mm256_setzero_ps(), vec), vec) }
```

<a id="sym-497848"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 372 · prototype

```
_SimdType<S,8> _SimdType::ValueCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-497849"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 375 · prototype

```
_SimdType<S,8> _SimdType::BitwiseCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-497850"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 378 · function

```
_SimdType<float,8> _SimdType::ValueCast() const
```

Границы Ctags · строки 378–378

```
378 Возвращает _SimdType<float, 8>{ simde_mm256_cvtepi32_ps(vec) }
```

<a id="sym-497851"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 379 · function

```
_SimdType<int,8> _SimdType::ValueCast() const
```

Границы Ctags · строки 379–383

```
382 Возвращает _SimdType<int, 8>{ simde_mm256_cvtps_epi32(((*this) - _SimdType(0.5f)).vec) }
```

<a id="sym-497852"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 385 · function

```
_SimdType<float,8> _SimdType::BitwiseCast() const
```

Границы Ctags · строки 385–385

```
385 Возвращает _SimdType<float, 8>{ simde_mm256_castsi256_ps (vec) }
```

<a id="sym-497853"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 386 · function

```
_SimdType<int,8> _SimdType::BitwiseCast() const
```

Границы Ctags · строки 386–386

```
386 Возвращает _SimdType<int, 8>{ simde_mm256_castps_si256(vec) }
```

<a id="sym-497854"></a>

## operator &&

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 388 · function

```
_SimdType<bool,8> operator &&(const _SimdType<bool,8> & a,const _SimdType<bool,8> & b)
```

AST · строки 388–388

```
388 Возвращает _SimdType<bool, 8>{ simde_mm256_and_si256(a.vec, b.vec) }
```

<a id="sym-497855"></a>

## operator ||

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 389 · function

```
_SimdType<bool,8> operator ||(const _SimdType<bool,8> & a,const _SimdType<bool,8> & b)
```

AST · строки 389–389

```
389 Возвращает _SimdType<bool, 8>{ simde_mm256_or_si256(a.vec, b.vec) }
```

<a id="sym-497856"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 391 · function

```
_SimdType<bool,8> operator ==(const _SimdType<int,8> & a,const _SimdType<int,8> & b)
```

AST · строки 391–391

```
391 Возвращает _SimdType<bool, 8>{ simde_mm256_cmpeq_epi32(a.vec, b.vec) }
```

<a id="sym-497857"></a>

## operator >

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 392 · function

```
_SimdType<bool,8> operator >(const _SimdType<int,8> & a,const _SimdType<int,8> & b)
```

AST · строки 392–392

```
392 Возвращает _SimdType<bool, 8>{ simde_mm256_cmpgt_epi32(a.vec, b.vec) }
```

<a id="sym-497858"></a>

## operator <=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 393 · function

```
_SimdType<bool,8> operator <=(const _SimdType<int,8> & a,const _SimdType<int,8> & b)
```

AST · строки 393–393

```
393 Возвращает ((b > a) || (a == b))
```

<a id="sym-497859"></a>

## operator <

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 394 · function

```
_SimdType<bool,8> operator <(const _SimdType<int,8> & a,const _SimdType<int,8> & b)
```

AST · строки 394–394

```
394 Возвращает (b > a)
```

<a id="sym-497860"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 396 · function

```
_SimdType<bool,8> operator ==(const _SimdType<float,8> & a,const _SimdType<float,8> & b)
```

AST · строки 396–398

```
397 Возвращает _SimdType<bool, 8>{ simde_mm256_castps_si256(simde_mm256_cmp_ps(a.vec, b.vec, SIMDE_CMP_EQ_OS)) }
```

<a id="sym-497861"></a>

## operator !=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 399 · function

```
_SimdType<bool,8> operator !=(const _SimdType<float,8> & a,const _SimdType<float,8> & b)
```

AST · строки 399–401

```
400 Возвращает _SimdType<bool, 8>{ simde_mm256_castps_si256(simde_mm256_cmp_ps(a.vec, b.vec, SIMDE_CMP_NEQ_OS)) }
```

<a id="sym-497862"></a>

## operator <=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 402 · function

```
_SimdType<bool,8> operator <=(const _SimdType<float,8> & a,const _SimdType<float,8> & b)
```

AST · строки 402–404

```
403 Возвращает _SimdType<bool, 8>{ simde_mm256_castps_si256(simde_mm256_cmp_ps(a.vec, b.vec, SIMDE_CMP_LE_OS)) }
```

<a id="sym-497863"></a>

## operator <

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 405 · function

```
_SimdType<bool,8> operator <(const _SimdType<float,8> & a,const _SimdType<float,8> & b)
```

AST · строки 405–407

```
406 Возвращает _SimdType<bool, 8>{ simde_mm256_castps_si256(simde_mm256_cmp_ps(a.vec, b.vec, SIMDE_CMP_LT_OS)) }
```

<a id="sym-497864"></a>

## operator >

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 408 · function

```
_SimdType<bool,8> operator >(const _SimdType<float,8> & a,const _SimdType<float,8> & b)
```

AST · строки 408–410

```
409 Возвращает _SimdType<bool, 8>{ simde_mm256_castps_si256(simde_mm256_cmp_ps(a.vec, b.vec, SIMDE_CMP_GT_OS)) }
```

<a id="sym-497865"></a>

## Abs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 412 · function

```
_SimdType<float,8> Abs(const _SimdType<float,8> & value)
```

Возвращает результат value.Abs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–412

```
412 Возвращает value.Abs()
```

<a id="sym-497866"></a>

## Min

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 413 · function

```
_SimdType<float,8> Min(const _SimdType<float,8> & value1,const _SimdType<float,8> & value2)
```

AST · строки 413–418

```
415 Возвращает _SimdType<float, 8>{ simde_mm256_min_ps( value1.vec, value2.vec) }
```

<a id="sym-497867"></a>

## Max

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 420 · function

```
_SimdType<float,8> Max(const _SimdType<float,8> & value1,const _SimdType<float,8> & value2)
```

AST · строки 420–425

```
422 Возвращает _SimdType<float, 8>{ simde_mm256_max_ps( value1.vec, value2.vec) }
```

<a id="sym-497868"></a>

## Sqrt

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Simd.h, строка 427 · function

```
_SimdType<float,8> Sqrt(const _SimdType<float,8> & value)
```

AST · строки 427–427

```
427 Возвращает _SimdType<float, 8>{ simde_mm256_sqrt_ps(value.vec) }
```

<a id="sym-497869"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Utils.h, строка 19 · function

```
CARBON_DISABLE_SIMDE_WARNINGS CARBON_REENABLE_SIMDE_WARNINGS CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 19–30

```
25 Объявляет — const simde__m128 perm1 = simde_mm_shuffle_ps(value, value, SIMDE_MM_SHUFFLE(3, 3, 1, 1));
26 Объявляет — const simde__m128 sum1 = simde_mm_add_ps(value, perm1);
27 Объявляет — const simde__m128 perm2 = simde_mm_movehl_ps(perm1, sum1);
28 Объявляет — const simde__m128 sum2 = simde_mm_add_ss(sum1, perm2);
29 Возвращает simde_mm_cvtss_f32(sum2)
```

<a id="sym-497870"></a>

## mul_epi32_sse2

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Utils.h, строка 32 · function

```
simde__m128i mul_epi32_sse2(const simde__m128i & a,const simde__m128i & b)
```

AST · строки 32–41

```
34 Ветка препроцессора — #if defined(__clang__) && !defined(__SSE4_1__)
35   Объявляет — simde__m128i tmp1 = simde_mm_mul_epu32(a, b);
36   Объявляет — simde__m128i tmp2 = simde_mm_mul_epu32(simde_mm_srli_si128(a, 4), simde_mm_srli_si128(b, 4));
37   Возвращает simde_mm_unpacklo_epi32(simde_mm_shuffle_epi32(tmp1, SIMDE_MM_SHUFFLE(0, 0, 2, 0)), simde_mm_shuffle_epi32(tmp2, SIMDE_MM_SHUFFLE(0, 0, 2, 0)))
38   Ветка препроцессора — #else
39     Возвращает simde_mm_mullo_epi32(a, b)
```

<a id="sym-497871"></a>

## HorizontalSum

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/Utils.h, строка 47 · function

```
float HorizontalSum(simde__m256 value)
```

AST · строки 47–51

```
48 Объявляет — const simde__m128 first = simde_mm256_castps256_ps128(value);
49 Объявляет — const simde__m128 second = simde_mm256_extractf128_ps(value, 1);
50 Возвращает HorizontalSum(simde_mm_add_ps(first, second))
```

<a id="sym-497872"></a>

## VertexUnpack

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/VertexUnpack.h, строка 27 · function

```
VertexPack128 VertexUnpack(const simde__m128 & v0,const simde__m128 & v1,const simde__m128 & v2)
```

AST · строки 27–49

```
38 Объявляет — const simde__m128 tmp0 = simde_mm_shuffle_ps(v1, v2, SIMDE_MM_SHUFFLE(1, 0, 3, 2));
39 Объявляет — const simde__m128 v0n = simde_mm_shuffle_ps(v0, tmp0, SIMDE_MM_SHUFFLE(3, 0, 3, 0));
41 Объявляет — const simde__m128 tmp1 = simde_mm_shuffle_ps(v0, v1, SIMDE_MM_SHUFFLE(1, 0, 1, 0));
42 Объявляет — const simde__m128 tmp2 = simde_mm_shuffle_ps(v1, v2, SIMDE_MM_SHUFFLE(3, 2, 3, 2));
43 Объявляет — const simde__m128 v1n = simde_mm_shuffle_ps(tmp1, tmp2, SIMDE_MM_SHUFFLE(2, 1, 2, 1));
45 Объявляет — const simde__m128 tmp3 = simde_mm_shuffle_ps(v0, v1, SIMDE_MM_SHUFFLE(1, 0, 3, 2));
46 Объявляет — const simde__m128 v2n = simde_mm_shuffle_ps(tmp3, v2, SIMDE_MM_SHUFFLE(3, 0, 3, 0));
48 Возвращает { v0n, v1n, v2n }
```

<a id="sym-497873"></a>

## VertexUnpack

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/VertexUnpack.h, строка 70 · function

```
VertexPack256 VertexUnpack(const simde__m256 & v0,const simde__m256 & v1,const simde__m256 & v2)
```

AST · строки 70–97

```
81 Объявляет — const simde__m128 p00 = simde_mm256_extractf128_ps(v0, 0);
82 Объявляет — const simde__m128 p01 = simde_mm256_extractf128_ps(v0, 1);
83 Объявляет — const simde__m128 p10 = simde_mm256_extractf128_ps(v1, 0);
84 Объявляет — const simde__m128 p11 = simde_mm256_extractf128_ps(v1, 1);
85 Объявляет — const simde__m128 p20 = simde_mm256_extractf128_ps(v2, 0);
86 Объявляет — const simde__m128 p21 = simde_mm256_extractf128_ps(v2, 1);
87 Объявляет — auto [r0, r1, r2] = VertexUnpack(p00, p01, p10);
88 Объявляет — auto [r3, r4, r5] = VertexUnpack(p11, p20, p21);
90 Объявляет — simde__m256 c0 = simde_mm256_castps128_ps256(r0);
91 Записывает в c0 значение simde_mm256_insertf128_ps(c0, r3, 1)
92 Объявляет — simde__m256 c1 = simde_mm256_castps128_ps256(r1);
93 Записывает в c1 значение simde_mm256_insertf128_ps(c1, r4, 1)
94 Объявляет — simde__m256 c2 = simde_mm256_castps128_ps256(r2);
95 Записывает в c2 значение simde_mm256_insertf128_ps(c2, r5, 1)
96 Возвращает { c0, c1, c2 }
```

<a id="sym-497874"></a>

## VertexUnpack

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/simd/VertexUnpack.h, строка 102 · function

```
std::tuple<_SimdType<T,C>,_SimdType<T,C>,_SimdType<T,C>> VertexUnpack(const _SimdType<T,C> & v0,const _SimdType<T,C> & v1,const _SimdType<T,C> & v2)
```

AST · строки 102–106

```
104 Объявляет — auto unpacked = TITAN_NAMESPACE::VertexUnpack(v0.vec, v1.vec, v2.vec);
105 Возвращает { _SimdType<T, C>(std::move(unpacked.v0)), _SimdType<T, C>(std::move(unpacked.v1)), _SimdType<T, C>(std::move(unpacked.v2)) }
```

<a id="sym-497875"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Base64.h, строка 10 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

Определения для побайтово совпадающих копий заголовка · [копия 1](symbols-0486.md#sym-485816)

<a id="sym-497876"></a>

## Base64Decode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Base64.h, строка 26 · prototype

```
bool Base64Decode(std::string const & encodedString,std::vector<unsigned char> & decodedData)
```

[Разбор связанной реализации](symbols-0499.md#sym-498120)

Комментарий исходника

```
Perform base64 decoding of string to return binary data using base64 alphabet defined in RFC 4648 ( https://en.wikipedia.org/wiki/Base64 )
 @param[in] encodedString: the base64 encoded string (length must be a multiple of 4).
 @param[out] decodedData: the base64 decoded data
 @returns true if decoded successfully, false otherwise (ie encoded string is not valid base64 data)
```

<a id="sym-497877"></a>

## Base64Decode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Base64.h, строка 34 · prototype

```
std::string Base64Decode(std::string const & encodedString)
```

[Разбор связанной реализации](symbols-0499.md#sym-498121)

Комментарий исходника

```
Perform base64 decoding of string to return binary data using base64 alphabet defined in RFC 4648 ( https://en.wikipedia.org/wiki/Base64 )
 @param[in] encodedString: the base64 encoded string (length must be a multiple of 4).
 @returns The decoded binary string
 @throws exception if string cannot be decoded (ie encoded string is not valid base64 data).
```

<a id="sym-497878"></a>

## IsBase64Data

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Base64.h, строка 37 · prototype

```
bool IsBase64Data(const std::string & encodedString)
```

[Разбор связанной реализации](symbols-0499.md#sym-498122)

Комментарий исходника

```
! @return True if string is base64 data
```

<a id="sym-497879"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Env.h, строка 7 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0499.md#sym-498123)

<a id="sym-497880"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/FlattenJson.h, строка 8 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0499.md#sym-498124)

<a id="sym-497881"></a>

## FlattenJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/FlattenJson.h, строка 25 · prototype

```
JsonElement FlattenJson(const std::string & fileName)
```

[Разбор связанной реализации](symbols-0499.md#sym-498126)

Комментарий исходника

```
Load the selected file as Json and flatten it, ie for any strings in the Json file, if they exist as a file, if the file extension is .json
 they will be loaded as json, and if not, they will be loaded as binary and converted to a Base64 string and embedded in the output json
 @param[in] fileName: the filename of the Json file to flatten
 @returns the flattened Json
```

<a id="sym-497882"></a>

## ObjectPool::ObjectPool

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ObjectPool.h, строка 24 · function

```
ObjectPool::ObjectPool()
```

AST · строки 24–24

```
24 Инициализирует — : m_selfPtr(std::make_shared<ObjectPool<T>*>(this))
24 Пустое тело функции.
```

<a id="sym-497883"></a>

## ObjectPool::Aquire

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ObjectPool.h, строка 26 · function

```
std::shared_ptr<T> ObjectPool::Aquire()
```

AST · строки 26–52

```
28 Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
29 Объявляет — T* rawPtr;
30 Если (m_objects.size() > 0)
32   Записывает в rawPtr значение m_objects.top().release()
33   Вызывает m_objects.pop()
35 Иначе
37   Записывает в rawPtr значение new T
38   Операция — m_totalCreatedObjects++
40 Объявляет — std::weak_ptr<ObjectPool<T>*> poolWeakPtr = m_selfPtr;
41 Объявляет — auto releaseFunctor = [poolWeakPtr](T* ptr) { if (auto poolPtr = poolWeakPtr.lock()) { (*poolPtr)->Release(std::unique_ptr<T>(ptr)); } else { std::default_delete<T>()(ptr); } };
51 Возвращает std::shared_ptr<T>(rawPtr, releaseFunctor)
```

<a id="sym-497884"></a>

## ObjectPool::Aquire::__anon593a66170102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ObjectPool.h, строка 41 · function

```
ObjectPool::Aquire::__anon593a66170102(T* ptr)
```

Лямбда AST · строки 41–50

```
41 Захват лямбды — [poolWeakPtr]
42 Если (auto poolPtr = poolWeakPtr.lock())
44   Вызывает (*poolPtr)->Release(std::unique_ptr<T>(ptr))
46 Иначе
48   Вызывает std::default_delete<T>()(ptr)
```

<a id="sym-497885"></a>

## ObjectPool::Size

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ObjectPool.h, строка 54 · function

```
size_t ObjectPool::Size() const
```

AST · строки 54–58

```
56 Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
57 Возвращает m_objects.size()
```

<a id="sym-497886"></a>

## ObjectPool::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ObjectPool.h, строка 61 · function

```
void ObjectPool::Clear()
```

AST · строки 61–69

```
63 Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
64 Цикл с условием — while (m_objects.size() > 0)
66   Вызывает m_objects.pop()
67   Операция — m_totalCreatedObjects--
```

<a id="sym-497887"></a>

## ObjectPool::TotalSize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ObjectPool.h, строка 72 · function

```
size_t ObjectPool::TotalSize() const
```

AST · строки 72–76

```
74 Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
75 Возвращает m_totalCreatedObjects
```

<a id="sym-497888"></a>

## ObjectPool::Release

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ObjectPool.h, строка 79 · function

```
void ObjectPool::Release(std::unique_ptr<T> && obj)
```

AST · строки 79–83

```
81 Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
82 Вызывает m_objects.push(std::move(obj))
```

<a id="sym-497889"></a>

## AbstractProgressReporter::~AbstractProgressReporter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 24 · prototype

```
AbstractProgressReporter::~AbstractProgressReporter()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497890"></a>

## AbstractProgressReporter::StartProgress

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 31 · prototype

```
void AbstractProgressReporter::StartProgress(const char * message)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-497891"></a>

## AbstractProgressReporter::SetProgress

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 38 · prototype

```
void AbstractProgressReporter::SetProgress(float progress)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-497892"></a>

## AbstractProgressReporter::EndProgress

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 43 · prototype

```
void AbstractProgressReporter::EndProgress()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-497893"></a>

## CLIProgressReporter::CLIProgressReporter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 66 · prototype

```
CLIProgressReporter::CLIProgressReporter(unsigned int barLength=50,unsigned int barStart=40,char barPin='=')
```

[Разбор связанной реализации](symbols-0499.md#sym-498127)

Комментарий исходника

```
Default Constructor.

@param barLength How many character will there be to represent the 100% process.
@param barStart The offset character count, acting as a TAB character to denote
the offset between the message and progress bar.
@param barPin Character that is used to represent a single pin inside the progress bar.
```

<a id="sym-497894"></a>

## CLIProgressReporter::~CLIProgressReporter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 68 · prototype

```
CLIProgressReporter::~CLIProgressReporter()
```

[Разбор связанной реализации](symbols-0499.md#sym-498128)

<a id="sym-497895"></a>

## CLIProgressReporter::Silence

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 71 · prototype

```
void CLIProgressReporter::Silence()
```

[Разбор связанной реализации](symbols-0499.md#sym-498131)

Комментарий исходника

```
Silence the reporter output (ignore it's update to the stream)
```

<a id="sym-497896"></a>

## CLIProgressReporter::Unsilence

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 74 · prototype

```
void CLIProgressReporter::Unsilence()
```

[Разбор связанной реализации](symbols-0499.md#sym-498132)

Комментарий исходника

```
Continue pushing printouts to the stream.
```

<a id="sym-497897"></a>

## CLIProgressReporter::SetStream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 85 · prototype

```
void CLIProgressReporter::SetStream(std::ostream * stream)
```

[Разбор связанной реализации](symbols-0499.md#sym-498133)

Комментарий исходника

```
Set custom output stream to which the utility prints progress.

By default, constructor sets this field to std::cout.

@warning Stream instance must live as long as it is the lifetime of
this instance. CLIProgressReporter does not take ownership of
the stream instance.
```

<a id="sym-497898"></a>

## CLIProgressReporter::StartProgress

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 87 · prototype

```
void CLIProgressReporter::StartProgress(const char * message)
```

[Разбор связанной реализации](symbols-0499.md#sym-498129)

<a id="sym-497899"></a>

## CLIProgressReporter::SetProgress

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 88 · prototype

```
void CLIProgressReporter::SetProgress(float progress)
```

[Разбор связанной реализации](symbols-0499.md#sym-498137)

<a id="sym-497900"></a>

## CLIProgressReporter::EndProgress

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 89 · prototype

```
void CLIProgressReporter::EndProgress()
```

[Разбор связанной реализации](symbols-0499.md#sym-498130)

<a id="sym-497901"></a>

## CLIProgressReporter::PrintProgress

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 95 · prototype

```
void CLIProgressReporter::PrintProgress()
```

[Разбор связанной реализации](symbols-0499.md#sym-498136)

<a id="sym-497902"></a>

## CLIProgressReporter::PrintProgressEnd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 96 · prototype

```
void CLIProgressReporter::PrintProgressEnd()
```

[Разбор связанной реализации](symbols-0499.md#sym-498134)

<a id="sym-497903"></a>

## IncrementingProgressReporter::IncrementingProgressReporter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 106 · function

```
IncrementingProgressReporter::IncrementingProgressReporter(AbstractProgressReporter * progressReporter)
```

AST · строки 106–110

```
107 Инициализирует — : m_progressReporter(progressReporter) , m_numSteps(1) , m_count(0)
110 Пустое тело функции.
```

<a id="sym-497904"></a>

## IncrementingProgressReporter::StartProgress

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 121 · function

```
void IncrementingProgressReporter::StartProgress(const char * message,int numSteps)
```

AST · строки 121–126

```
123 Записывает в m_numSteps значение std::max<int>(1, numSteps)
124 Записывает в m_count значение 0
125 Если (m_progressReporter)
125   Вызывает m_progressReporter->StartProgress(message)
```

<a id="sym-497905"></a>

## IncrementingProgressReporter::Update

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 128 · function

```
void IncrementingProgressReporter::Update()
```

AST · строки 128–134

```
130 Если (m_progressReporter)
131   Вызывает m_count.fetch_add(1)
132   Вызывает m_progressReporter->SetProgress((float)m_count/(float)m_numSteps)
```

<a id="sym-497906"></a>

## IncrementingProgressReporter::EndProgress

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 139 · function

```
void IncrementingProgressReporter::EndProgress()
```

AST · строки 139–144

```
141 Если (m_progressReporter)
142   Вызывает m_progressReporter->EndProgress()
```

<a id="sym-497907"></a>

## Stopwatch::Stopwatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 20 · function

```
Stopwatch::Stopwatch()
```

AST · строки 20–21

```
20 Инициализирует — : m_tick(Timer::now())
20 Пустое тело функции.
```

<a id="sym-497908"></a>

## Stopwatch::~Stopwatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 23 · function

```
Stopwatch::~Stopwatch()
```

AST · строки 23–24

```
23 Пустое тело функции.
```

<a id="sym-497909"></a>

## Stopwatch::Tick

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 31 · function

```
std::chrono::duration<double> Stopwatch::Tick()
```

AST · строки 31–39

```
32 Объявляет — auto const lastTick = m_tick;
33 Записывает в m_tick значение Timer::now()
36 Вызывает m_allTimes.push_back(m_tick - lastTick)
38 Возвращает this->LastTime()
```

<a id="sym-497910"></a>

## Stopwatch::Reset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 44 · function

```
void Stopwatch::Reset()
```

AST · строки 44–47

```
45 Записывает в m_tick значение Timer::now()
46 Вызывает m_allTimes.clear()
```

<a id="sym-497911"></a>

## Stopwatch::LastTime

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 50 · function

```
std::chrono::duration<double> Stopwatch::LastTime()
```

Возвращает результат m_allTimes.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–52

```
51 Возвращает m_allTimes.back()
```

<a id="sym-497912"></a>

## Stopwatch::ElapsedTime

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 55 · function

```
std::chrono::duration<double> Stopwatch::ElapsedTime()
```

AST · строки 55–60

```
56 Объявляет — auto const lastTick = this->m_tick;
57 Объявляет — auto const nowTick = Timer::now();
59 Возвращает nowTick - lastTick
```

<a id="sym-497913"></a>

## Stopwatch::TotalTime

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 63 · function

```
std::chrono::duration<double> Stopwatch::TotalTime()
```

AST · строки 63–66

```
64 Объявляет — std::chrono::duration<double> duration{};
65 Возвращает std::accumulate(this->m_allTimes.begin(), this->m_allTimes.end(), duration)
```

<a id="sym-497914"></a>

## Stopwatch::AllTimes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 69 · function

```
const std::vector<std::chrono::duration<double>> & Stopwatch::AllTimes() const
```

Границы Ctags · строки 69–71

```
70 Возвращает this->m_allTimes
```

<a id="sym-497915"></a>

## SteadyStopwatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 79 · function

```
Stopwatch<std::chrono::steady_clock> SteadyStopwatch()
```

AST · строки 79–81

```
80 Возвращает Stopwatch<std::chrono::steady_clock>()
```

<a id="sym-497916"></a>

## HighResolutionStopwatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 84 · function

```
Stopwatch<std::chrono::high_resolution_clock> HighResolutionStopwatch()
```

AST · строки 84–86

```
85 Возвращает Stopwatch<std::chrono::high_resolution_clock>()
```

<a id="sym-497917"></a>

## SystemStopwatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 89 · function

```
Stopwatch<std::chrono::system_clock> SystemStopwatch()
```

AST · строки 89–91

```
90 Возвращает Stopwatch<std::chrono::system_clock>()
```

<a id="sym-497918"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/StringFormat.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–24

```
16 Объявляет — const size_t size = std::snprintf(nullptr, 0, format.c_str(), args ...) + 1;
17 Если (size <= 0)
19   Вызывает CARBON_CRITICAL("Error during formatting of {}", format)
21 Объявляет — std::unique_ptr<char[]> buf(new char[size]);
22 Вызывает std::snprintf(buf.get(), size, format.c_str(), args ...)
23 Возвращает std::string(buf.get(), buf.get() + size - 1)
```

<a id="sym-497919"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/StringReplace.h, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–24

```
13 Если (pattern == replacement)
13   Возвращает input
15 Объявляет — std::string newString = input;
16 Цикл с условием — while (true)
18   Объявляет — auto pos = newString.find(pattern);
19   Если (pos == std::string::npos)
19     Возвращает newString
20   Вызывает newString.erase(pos, pattern.size())
21   Вызывает newString.insert(pos, replacement)
23 Возвращает newString
```

<a id="sym-497920"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/StringUtils.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–17

```
15 Если (suffix.size() > input.size())
15   Возвращает false
16 Возвращает (input.substr(input.size() - suffix.size()) == suffix)
```

<a id="sym-497921"></a>

## StringStartsWith

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/StringUtils.h, строка 19 · function

```
bool StringStartsWith(const std::string & input,const std::string & prefix)
```

AST · строки 19–23

```
21 Если (prefix.size() > input.size())
21   Возвращает false
22 Возвращает (input.substr(0, prefix.size()) == prefix)
```

<a id="sym-497922"></a>

## StringToLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/StringUtils.h, строка 25 · function

```
std::string StringToLower(const std::string & input)
```

AST · строки 25–32

```
27 Объявляет — std::string str = input;
28 Вызывает std::transform(str.begin(), str.end(), str.begin(), [](unsigned char c){ return static_cast<unsigned char>(std::tolower(c)); })
31 Возвращает str
```

<a id="sym-497923"></a>

## StringToLower::__anonf852604e0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/StringUtils.h, строка 28 · function

```
StringToLower::__anonf852604e0102(unsigned char c)
```

Лямбда AST · строки 28–30

```
28 Захват лямбды — []
29 Возвращает static_cast<unsigned char>(std::tolower(c))
```

<a id="sym-497924"></a>

## Split

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/StringUtils.h, строка 34 · function

```
std::vector<std::string> Split(const std::string & str,const std::string & delim)
```

AST · строки 34–58

```
36 Если (delim.empty())
36   Возвращает { str }
37 Объявляет — std::vector<std::string> tokens;
38 Объявляет — size_t start = 0;
39 Цикл с условием — while (start < str.size())
41   Объявляет — size_t pos = str.find(delim, start);
42   Если (pos == std::string::npos)
44     Вызывает tokens.push_back(str.substr(start))
45     Выходит из ближайшего цикла или switch — break;
47   Иначе
49     Вызывает tokens.push_back(str.substr(start, pos - start))
50     Записывает в start значение pos + delim.size()
52   Если (start == str.size())
54     Вызывает tokens.push_back("")
57 Возвращает tokens
```

<a id="sym-497925"></a>

## Trim

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/StringUtils.h, строка 60 · function

```
std::string Trim(const std::string & s)
```

AST · строки 60–75

```
62 Объявляет — std::string::const_iterator it = s.begin();
63 Цикл с условием — while (it != s.end() && std::isspace(static_cast<unsigned char>(*it)))
65   Операция — ++it
68 Объявляет — std::string::const_reverse_iterator rit = s.rbegin();
69 Цикл с условием — while (rit.base() != it && std::isspace(static_cast<unsigned char>(*rit)))
71   Операция — ++rit
74 Возвращает std::string(it, rit.base())
```

<a id="sym-497926"></a>

## Utf8Path

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/StringUtils.h, строка 77 · function

```
std::filesystem::path Utf8Path(const std::string & utf8)
```

AST · строки 77–79

```
78 Возвращает std::filesystem::path(std::u8string(utf8.begin(), utf8.end()))
```

<a id="sym-497927"></a>

## TaskThreadPoolStd::GlobalInstance

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 26 · prototype

```
std::shared_ptr<TaskThreadPoolStd> TaskThreadPoolStd::GlobalInstance(bool createIfNotAvailable,int numThreads=MaxNumThreads ())
```

Реализация для этой записи пока не установлена.

<a id="sym-497928"></a>

## TaskThreadPoolStd::ParallelFor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 27 · prototype

```
void TaskThreadPoolStd::ParallelFor(int number,std::function<void (int)> && Body)
```

[Разбор связанной реализации](symbols-0499.md#sym-498149)

<a id="sym-497929"></a>

## TaskThreadPoolStd::TaskThreadPoolStd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 29 · prototype

```
TaskThreadPoolStd::TaskThreadPoolStd(int numThreads)
```

[Разбор связанной реализации](symbols-0499.md#sym-498139)

<a id="sym-497930"></a>

## TaskThreadPoolStd::~TaskThreadPoolStd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 30 · prototype

```
TaskThreadPoolStd::~TaskThreadPoolStd()
```

[Разбор связанной реализации](symbols-0499.md#sym-498141)

<a id="sym-497931"></a>

## TaskThreadPoolStd::Stop

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 32 · prototype

```
void TaskThreadPoolStd::Stop()
```

[Разбор связанной реализации](symbols-0499.md#sym-498145)

<a id="sym-497932"></a>

## TaskThreadPoolStd::NumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 34 · function

```
size_t TaskThreadPoolStd::NumThreads() const
```

Возвращает результат m_workerThreads.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает m_workerThreads.size()
```

<a id="sym-497933"></a>

## TaskThreadPoolStd::SetNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 35 · prototype

```
void TaskThreadPoolStd::SetNumThreads(int numThreads)
```

[Разбор связанной реализации](symbols-0499.md#sym-498143)

<a id="sym-497934"></a>

## TaskThreadPoolStd::MaxNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 36 · prototype

```
size_t TaskThreadPoolStd::MaxNumThreads()
```

[Разбор связанной реализации](symbols-0499.md#sym-498142)

<a id="sym-497935"></a>

## TaskThreadPoolStd::AddTask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 38 · prototype

```
TaskFutureStd TaskThreadPoolStd::AddTask(std::function<void ()> && task)
```

[Разбор связанной реализации](symbols-0499.md#sym-498148)

<a id="sym-497936"></a>

## TaskThreadPoolStd::AddTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 40 · prototype

```
void TaskThreadPoolStd::AddTaskRangeAndWait(int numTasks,const std::function<void (int,int)> & processFunction,int numThreadsToUseHint=-1)
```

[Разбор связанной реализации](symbols-0499.md#sym-498151)

<a id="sym-497937"></a>

## TaskThreadPoolStd::RunTask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 43 · prototype

```
void TaskThreadPoolStd::RunTask()
```

[Разбор связанной реализации](symbols-0499.md#sym-498147)

Комментарий исходника

```
! explicitly run a task
```

<a id="sym-497938"></a>

## TaskThreadPoolStd::RunWorkerThread

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 46 · prototype

```
void TaskThreadPoolStd::RunWorkerThread()
```

[Разбор связанной реализации](symbols-0499.md#sym-498146)

<a id="sym-497939"></a>

## TaskFutureStd::TaskFutureStd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 59 · function

```
TaskFutureStd::TaskFutureStd()
```

AST · строки 59–59

```
59 Инициализирует — : m_future(), m_pool(nullptr)
59 Пустое тело функции.
```

<a id="sym-497940"></a>

## TaskFutureStd::TaskFutureStd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 60 · function

```
TaskFutureStd::TaskFutureStd(std::future<void> && future,TaskThreadPoolStd * pool)
```

AST · строки 60–60

```
60 Инициализирует — : m_future(std::move(future)), m_pool(pool)
60 Пустое тело функции.
```

<a id="sym-497941"></a>

## TaskFutureStd::TaskFutureStd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 61 · prototype

```
TaskFutureStd::TaskFutureStd(TaskFutureStd &&)
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497942"></a>

## TaskFutureStd::TaskFutureStd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 62 · prototype

```
TaskFutureStd::TaskFutureStd(const TaskFutureStd &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-497943"></a>

## TaskFutureStd::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 63 · prototype

```
TaskFutureStd & TaskFutureStd::operator =(TaskFutureStd &&)
```

Явное объявление · строки 63–63

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-497944"></a>

## TaskFutureStd::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 64 · prototype

```
TaskFutureStd & TaskFutureStd::operator =(const TaskFutureStd &)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-497945"></a>

## TaskFutureStd::Valid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 66 · prototype

```
bool TaskFutureStd::Valid() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498153)

<a id="sym-497946"></a>

## TaskFutureStd::Ready

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 67 · prototype

```
bool TaskFutureStd::Ready() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498154)

<a id="sym-497947"></a>

## TaskFutureStd::Wait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 68 · prototype

```
void TaskFutureStd::Wait()
```

[Разбор связанной реализации](symbols-0499.md#sym-498155)

<a id="sym-497948"></a>

## TaskFuturesStd::TaskFuturesStd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 78 · prototype

```
TaskFuturesStd::TaskFuturesStd()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497949"></a>

## TaskFuturesStd::~TaskFuturesStd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 79 · prototype

```
TaskFuturesStd::~TaskFuturesStd()
```

[Разбор связанной реализации](symbols-0499.md#sym-498156)

<a id="sym-497950"></a>

## TaskFuturesStd::Reserve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 81 · function

```
void TaskFuturesStd::Reserve(size_t size)
```

Передаёт управление m_futures.reserve с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 81–81

```
81 Вызывает m_futures.reserve(size)
```

<a id="sym-497951"></a>

## TaskFuturesStd::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 83 · prototype

```
void TaskFuturesStd::Add(TaskFutureStd && future)
```

[Разбор связанной реализации](symbols-0499.md#sym-498157)

<a id="sym-497952"></a>

## TaskFuturesStd::Wait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 84 · prototype

```
void TaskFuturesStd::Wait()
```

[Разбор связанной реализации](symbols-0499.md#sym-498158)

<a id="sym-497953"></a>

## TaskThreadPoolUE::GlobalInstance

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 25 · prototype

```
std::shared_ptr<TaskThreadPoolUE> TaskThreadPoolUE::GlobalInstance(bool createIfNotAvailable,int numThreads=MaxNumThreads ())
```

Реализация для этой записи пока не установлена.

<a id="sym-497954"></a>

## TaskThreadPoolUE::ParallelFor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 26 · prototype

```
void TaskThreadPoolUE::ParallelFor(int number,std::function<void (int)> && Body)
```

Реализация для этой записи пока не установлена.

<a id="sym-497955"></a>

## TaskThreadPoolUE::TaskThreadPoolUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 28 · prototype

```
TaskThreadPoolUE::TaskThreadPoolUE()
```

[Разбор связанной реализации](symbols-0499.md#sym-498160)

<a id="sym-497956"></a>

## TaskThreadPoolUE::TaskThreadPoolUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 29 · prototype

```
TaskThreadPoolUE::TaskThreadPoolUE(int numThreads)
```

[Разбор связанной реализации](symbols-0499.md#sym-498161)

<a id="sym-497957"></a>

## TaskThreadPoolUE::~TaskThreadPoolUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 30 · prototype

```
TaskThreadPoolUE::~TaskThreadPoolUE()
```

[Разбор связанной реализации](symbols-0499.md#sym-498162)

<a id="sym-497958"></a>

## TaskThreadPoolUE::MaxNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 32 · prototype

```
size_t TaskThreadPoolUE::MaxNumThreads()
```

[Разбор связанной реализации](symbols-0499.md#sym-498164)

<a id="sym-497959"></a>

## TaskThreadPoolUE::Stop

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 34 · prototype

```
void TaskThreadPoolUE::Stop()
```

[Разбор связанной реализации](symbols-0499.md#sym-498163)

<a id="sym-497960"></a>

## TaskThreadPoolUE::NumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 35 · prototype

```
size_t TaskThreadPoolUE::NumThreads() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498165)

<a id="sym-497961"></a>

## TaskThreadPoolUE::SetNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 36 · prototype

```
void TaskThreadPoolUE::SetNumThreads(int numThreads)
```

[Разбор связанной реализации](symbols-0499.md#sym-498166)

<a id="sym-497962"></a>

## TaskThreadPoolUE::AddTask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 37 · prototype

```
TaskFutureUE TaskThreadPoolUE::AddTask(std::function<void ()> && InFunction)
```

[Разбор связанной реализации](symbols-0499.md#sym-498168)

<a id="sym-497963"></a>

## TaskThreadPoolUE::AddTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 38 · prototype

```
void TaskThreadPoolUE::AddTaskRangeAndWait(int numTasks,const std::function<void (int,int)> & processFunction,int numThreadsToUseHint=-1)
```

[Разбор связанной реализации](symbols-0499.md#sym-498169)

<a id="sym-497964"></a>

## TaskThreadPoolUE::RunTask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 39 · prototype

```
void TaskThreadPoolUE::RunTask()
```

[Разбор связанной реализации](symbols-0499.md#sym-498167)

<a id="sym-497965"></a>

## TaskFutureUE::TaskFutureUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 48 · prototype

```
TaskFutureUE::TaskFutureUE()
```

[Разбор связанной реализации](symbols-0499.md#sym-498172)

<a id="sym-497966"></a>

## TaskFutureUE::~TaskFutureUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 49 · prototype

```
TaskFutureUE::~TaskFutureUE()
```

[Разбор связанной реализации](symbols-0499.md#sym-498173)

<a id="sym-497967"></a>

## TaskFutureUE::TaskFutureUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 51 · prototype

```
TaskFutureUE::TaskFutureUE(FGraphEventRef Task)
```

[Разбор связанной реализации](symbols-0499.md#sym-498174)

<a id="sym-497968"></a>

## TaskFutureUE::TaskFutureUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 53 · prototype

```
TaskFutureUE::TaskFutureUE(TaskFutureUE &&)
```

[Разбор связанной реализации](symbols-0499.md#sym-498175)

<a id="sym-497969"></a>

## TaskFutureUE::TaskFutureUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 54 · prototype

```
TaskFutureUE::TaskFutureUE(const TaskFutureUE &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-497970"></a>

## TaskFutureUE::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 55 · prototype

```
TaskFutureUE & TaskFutureUE::operator =(TaskFutureUE &&)
```

[Разбор связанной реализации](symbols-0499.md#sym-498176)

<a id="sym-497971"></a>

## TaskFutureUE::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 56 · prototype

```
TaskFutureUE & TaskFutureUE::operator =(const TaskFutureUE &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-497972"></a>

## TaskFutureUE::Valid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 58 · prototype

```
bool TaskFutureUE::Valid() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498177)

<a id="sym-497973"></a>

## TaskFutureUE::Wait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 60 · prototype

```
void TaskFutureUE::Wait()
```

[Разбор связанной реализации](symbols-0499.md#sym-498178)

Комментарий исходника

```
bool Ready() const;
```

<a id="sym-497974"></a>

## TaskFuturesUE::TaskFuturesUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 70 · prototype

```
TaskFuturesUE::TaskFuturesUE()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497975"></a>

## TaskFuturesUE::~TaskFuturesUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 71 · prototype

```
TaskFuturesUE::~TaskFuturesUE()
```

[Разбор связанной реализации](symbols-0499.md#sym-498179)

<a id="sym-497976"></a>

## TaskFuturesUE::Reserve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 73 · function

```
void TaskFuturesUE::Reserve(size_t size)
```

Передаёт управление m_futures.reserve с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает m_futures.reserve(size)
```

<a id="sym-497977"></a>

## TaskFuturesUE::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 75 · prototype

```
void TaskFuturesUE::Add(TaskFutureUE && future)
```

[Разбор связанной реализации](symbols-0499.md#sym-498180)

<a id="sym-497978"></a>

## TaskFuturesUE::Wait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 76 · prototype

```
void TaskFuturesUE::Wait()
```

[Разбор связанной реализации](symbols-0499.md#sym-498181)

<a id="sym-497979"></a>

## TaskThreadPoolUtils::RunTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUtils.h, строка 33 · prototype

```
void TaskThreadPoolUtils::RunTaskRangeAndWait(std::shared_ptr<TaskThreadPool> threadPool,int range,const std::function<void (int,int)> & processFunction,int numThreadsToUseHint=-1)
```

[Разбор связанной реализации](symbols-0499.md#sym-498182)

Комментарий исходника

```
@brief Run the tasks range with the provided thread pool. If the thread pool is not available, run all tasks in one call to processing function

Thread pool will call the processing function (which takes the start and end indices) in parallel until the whole range
of tasks is processed. If the thread pool is not available, the processing function will be called for the whole range in the thread
that called this function

@note It is assumed that the first tasks starts with index 0 and that the last is at index (range - 1)

@param[in] threadPool            - thread pool to use
@param[in] range                 - range of tasks
@param[in] processingFunction    - function that takes start and end index for the tasks to be processed
@param[in] numThreadsToUseHint   - optional, hint on how many threads to use at once (default is -1 which means use max available)
```

<a id="sym-497980"></a>

## TaskThreadPoolUtils::RunTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/TaskThreadPoolUtils.h, строка 52 · prototype

```
void TaskThreadPoolUtils::RunTaskRangeAndWait(int range,const std::function<void (int,int)> & processFunction,int numThreadsToUseHint=-1,bool createThreadPoolIfNotAvailable=true)
```

[Разбор связанной реализации](symbols-0499.md#sym-498183)

Комментарий исходника

```
@brief Create thread pool (optional) and run the tasks range. If the thread pool is not available, run all tasks in one call to processing function

Thread pool will call the processing function (which takes the start and end indices) in parallel until the whole range
of tasks is processed. If the thread pool is not available (not created or cant be created), the processing function will be called for the whole
range in the thread that called this function

@note It is assumed that the first tasks starts with index 0 and that the last is at index (range - 1)

@param[in] range                             - range of tasks
@param[in] processingFunction                - function that takes start and end index for the tasks to be processed
@param[in] createThreadPoolIfNotAvailable    - optional, indicates should the thread pool be created if not already available (default is true)
@param[in] numThreadsToUseHint               - optional, hint on how many threads to use at once (default is -1 which means use max available)
```

<a id="sym-497981"></a>

## Timecode::Timecode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Timecode.h, строка 18 · prototype

```
Timecode::Timecode()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497982"></a>

## Timecode::Timecode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Timecode.h, строка 20 · function

```
Timecode::Timecode(int hours,int minutes,int seconds,int frames,double fps)
```

AST · строки 20–28

```
21 Инициализирует — : m_hours(hours) , m_minutes(minutes) , m_seconds(seconds) , m_frames(frames) , m_fps(fps)
27 Вызывает MakeCanonical()
```

<a id="sym-497983"></a>

## Timecode::AddSeconds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Timecode.h, строка 30 · function

```
void Timecode::AddSeconds(double seconds)
```

AST · строки 30–34

```
32 Обновляет m_frames операцией += с seconds * m_fps
33 Вызывает MakeCanonical()
```

<a id="sym-497984"></a>

## Timecode::Round

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Timecode.h, строка 36 · function

```
void Timecode::Round()
```

AST · строки 36–40

```
38 Записывает в m_frames значение double(static_cast<int>(m_frames + 0.5))
39 Вызывает MakeCanonical()
```

<a id="sym-497985"></a>

## Timecode::MakeCanonical

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Timecode.h, строка 42 · function

```
void Timecode::MakeCanonical()
```

AST · строки 42–53

```
44 Объявляет — const int additionalSeconds = static_cast<int>(m_frames / m_fps);
45 Записывает в m_frames значение fmod(m_frames, m_fps)
46 Обновляет m_seconds операцией += с additionalSeconds
47 Объявляет — const int additionalMinutes = m_seconds / 60;
48 Записывает в m_seconds значение m_seconds % 60
49 Обновляет m_minutes операцией += с additionalMinutes
50 Объявляет — const int additionalHours = m_minutes / 60;
51 Записывает в m_minutes значение m_minutes % 60
52 Обновляет m_hours операцией += с additionalHours
```

<a id="sym-497986"></a>

## Timecode::to_string

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Timecode.h, строка 55 · function

```
std::string Timecode::to_string() const
```

AST · строки 55–60

```
57 Объявляет — char str[64];
58 Вызывает snprintf(str, 64, "%02i:%02i:%02i:%02i", m_hours, m_minutes, m_seconds, static_cast<int>(m_frames))
59 Возвращает std::string(str)
```

<a id="sym-497987"></a>

## Timecode::GetFps

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Timecode.h, строка 62 · function

```
double Timecode::GetFps() const
```

AST · строки 62–62

```
62 Возвращает m_fps
```

<a id="sym-497988"></a>

## Timer::Timer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Timer.h, строка 14 · function

```
Timer::Timer()
```

Передаёт управление Restart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает Restart()
```

<a id="sym-497989"></a>

## Timer::Restart

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Timer.h, строка 19 · function

```
void Timer::Restart()
```

AST · строки 19–19

```
19 Записывает в m_start значение std::chrono::high_resolution_clock::now()
```

<a id="sym-497990"></a>

## Timer::Current

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/include/carbon/utils/Timer.h, строка 21 · function

```
double Timer::Current()
```

AST · строки 21–25

```
23 Объявляет — auto end = std::chrono::high_resolution_clock::now();
24 Возвращает std::chrono::duration_cast<std::chrono::nanoseconds>(end - m_start).count() / 1000000.0
```

<a id="sym-497991"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/common/Integration.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–13

```
10 Объявляет — static pma::AlignedMemoryResource mem;
11 Объявляет — static Integration params = {Logger(), &mem};
12 Возвращает params
```

<a id="sym-497992"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/common/Logger.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE) const
```

Границы Ctags · строки 8–23

```
12 Выбор ветви — switch (logLevel)
14   Ветка LogLevel::DEBUG
14     Возвращает "[DEBUG]:"
15   Ветка LogLevel::INFO
15     Возвращает "[INFO]:"
16   Ветка LogLevel::WARNING
16     Возвращает "[WARNING]:"
17   Ветка LogLevel::CRITICAL
17     Возвращает "[CRITICAL]:"
18   Ветка LogLevel::VERBOSE
18     Возвращает "[VERBOSE]:"
19   Ветка LogLevel::FATAL
19     Возвращает "[FATAL]:"
20   Ветка LogLevel::ERR
21   Ветка default
21     Возвращает "[ERROR]:"
```

<a id="sym-497993"></a>

## Logger::Logger

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/common/Logger.cpp, строка 25 · prototype

```
Logger::Logger()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497994"></a>

## Logger::Logger

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/common/Logger.cpp, строка 27 · function

```
Logger::Logger(LogFunction logFunction)
```

AST · строки 27–30

```
27 Инициализирует — : m_logFunction(logFunction)
29 Пустое тело функции.
```

<a id="sym-497995"></a>

## Logger::~Logger

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/common/Logger.cpp, строка 32 · prototype

```
Logger::~Logger()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497996"></a>

## Logger::DefaultLogger

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/common/Logger.cpp, строка 34 · function

```
void Logger::DefaultLogger(LogLevel logLevel,const char * format,...)
```

AST · строки 34–49

```
36 Объявляет — static std::mutex mut{};
37 Объявляет — std::lock_guard logGuard(mut);
38 Вызывает printf("%s", LogLevel2String(logLevel))
40 Объявляет — va_list Args;
41 Вызывает va_start(Args, format)
42 Вызывает vprintf(format, Args)
43 Вызывает va_end(Args)
45 Если (logLevel == LogLevel::FATAL)
47   Вызывает exit(-1)
```

<a id="sym-497997"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelOpenCV.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 5–10

```
9 Записывает в m_distortion значение Eigen::Vector<T, 5>::Zero()
```

<a id="sym-497998"></a>

## CameraModelOpenCV::~CameraModelOpenCV

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelOpenCV.cpp, строка 12 · prototype

```
CameraModelOpenCV::~CameraModelOpenCV()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-497999"></a>

## CameraModelOpenCV::GetDistortionParams

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelOpenCV.cpp, строка 15 · function

```
const Eigen::Vector<T,5> & CameraModelOpenCV::GetDistortionParams() const
```

Границы Ctags · строки 15–17

```
16 Возвращает m_distortion
```

<a id="sym-498000"></a>

## CameraModelOpenCV::SetDistortionParams

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelOpenCV.cpp, строка 20 · function

```
void CameraModelOpenCV::SetDistortionParams(const Eigen::Vector<T,5> & distortion)
```

Выполняет присваивание m_distortion из distortion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–22

```
21 Записывает в m_distortion значение distortion
```

