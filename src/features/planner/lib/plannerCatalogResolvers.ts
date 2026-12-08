import type { Product, ProductArea, ProductTree } from "../../../lib/types";

export function buildProductAreaOnlyTree(product: Product, productAreas: ProductArea[]): ProductTree {
  const sortedProductAreas = [...productAreas].sort((left, right) => left.sort_order - right.sort_order || left.name.localeCompare(right.name));
  return {
    product,
    product_areas: sortedProductAreas.map((product_area) => ({
      product_area,
      features: [],
    })),
    roots: sortedProductAreas.map((product_area) => ({
      id: product_area.id,
      node_type: "product_area",
      node_kind: product_area.node_kind,
      product_area_id: product_area.id,
      capability_id: null,
      parent_node_id: null,
      parent_node_type: null,
      depth: 0,
      name: product_area.name,
      description: product_area.description,
      summary: product_area.purpose,
      path: [product_area.name],
      allowed_child_kinds: ["capability"],
      children: [],
    })),
  };
}
