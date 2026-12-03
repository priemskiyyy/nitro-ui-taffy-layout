// A layout provider that does nothing: linked with the harness, it shows what the harness itself costs
// in time and memory, so that cost can be told apart from an engine's.
#include <NitroLayout/Layout.h>

static char node;

NLNodeRef NLCreate(float pixelsPerPoint) { (void)pixelsPerPoint; return (NLNodeRef)&node; }
void NLDestroy(NLNodeRef target) { (void)target; }
void NLSetScale(NLNodeRef target, float pixelsPerPoint) { (void)target; (void)pixelsPerPoint; }
void NLSetMeasureCallback(NLNodeRef target, void* context, NLMeasureCallback callback) { (void)target; (void)context; (void)callback; }
void NLSetFrameCallback(NLNodeRef target, void* context, NLFrameCallback callback) { (void)target; (void)context; (void)callback; }
void NLMarkDirty(NLNodeRef target) { (void)target; }
bool NLIsDirty(NLNodeRef target) { (void)target; return false; }
NLInsets NLGetInsets(NLNodeRef target) { (void)target; return (NLInsets){0, 0, 0, 0}; }
NLFrame NLGetFrame(NLNodeRef target) { (void)target; return (NLFrame){0, 0, 0, 0}; }
NLNodeRef NLParent(NLNodeRef target) { (void)target; return 0; }
NLNodeRef NLFirstChild(NLNodeRef target) { (void)target; return 0; }
NLNodeRef NLNextSibling(NLNodeRef target) { (void)target; return 0; }
size_t NLChildCount(NLNodeRef target) { (void)target; return 0; }
void NLAppendChild(NLNodeRef parent, NLNodeRef child) { (void)parent; (void)child; }
void NLInsertBefore(NLNodeRef parent, NLNodeRef child, NLNodeRef before) { (void)parent; (void)child; (void)before; }
void NLRemoveChild(NLNodeRef parent, NLNodeRef child) { (void)parent; (void)child; }
void NLSolve(NLNodeRef root, float width, float height) { (void)root; (void)width; (void)height; }
void NLApplyLayout(NLNodeRef root) { (void)root; }

#define LENGTH(name) void name(NLNodeRef target, float value, NLLengthUnit unit) { (void)target; (void)value; (void)unit; }
#define NUMBER(name) void name(NLNodeRef target, float value) { (void)target; (void)value; }
#define KIND(name, type) void name(NLNodeRef target, type value) { (void)target; (void)value; }
#define SIDE(name) void name(NLNodeRef target, NLEdge edge, float value, NLLengthUnit unit) { (void)target; (void)edge; (void)value; (void)unit; }
LENGTH(NLSetWidth) LENGTH(NLSetHeight) LENGTH(NLSetMinWidth) LENGTH(NLSetMaxWidth) LENGTH(NLSetMinHeight)
LENGTH(NLSetMaxHeight) LENGTH(NLSetRowGap) LENGTH(NLSetColumnGap)
NUMBER(NLSetAspectRatio) NUMBER(NLSetFlexGrow) NUMBER(NLSetFlexShrink) NUMBER(NLSetFlexBasis)
KIND(NLSetFlexDirection, NLFlexDirection) KIND(NLSetFlexWrap, NLFlexWrap) KIND(NLSetJustifyContent, NLJustification)
KIND(NLSetAlignItems, NLAlignment) KIND(NLSetAlignSelf, NLAlignment) KIND(NLSetPositionType, NLPositionType)
KIND(NLSetHidden, bool) KIND(NLSetOverflow, NLOverflow)
SIDE(NLSetInset) SIDE(NLSetMargin) SIDE(NLSetPadding)
void NLSetBorder(NLNodeRef target, NLEdge edge, float points) { (void)target; (void)edge; (void)points; }
