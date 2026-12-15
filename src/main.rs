use std::f64::consts::TAU;
use svg::node::element::path::Data;
use svg::node::element::Circle;
use svg::node::element::Definitions;
use svg::node::element::Filter;
use svg::node::element::FilterEffectDisplacementMap;
use svg::node::element::FilterEffectGaussianBlur;
use svg::node::element::FilterEffectTurbulence;
use svg::node::element::Group;
use svg::node::element::Mask;
use svg::node::element::Path as SVGPath;
use svg::node::element::Pattern;
use svg::node::element::Rectangle;
use svg::node::element::Use;
use svg::Document;

const ROOT_3: f64 = 1.7320508075688772;
const HEXAGON_RADIUS:f64 = 10.0;
const HEXAGON_HEIGHT:f64 = HEXAGON_RADIUS * ROOT_3;
const STROKE_WIDTH:f64 = 1.0;
const HEXAGON_ROUNDED_CORNER_RADIUS:f64 = STROKE_WIDTH * 1.5;
const HEXAGON_ANGLE:f64 = TAU / 6.0;
const BOARD_CELL_LOCATION_ROTATION:f64 = TAU / 12.0;

fn main() {
    {
        let board_size: u32 = 6; // Size 0 is a single hexagon, size N+1 is size N plus a ring of hexagons

        let tile_types = vec![
            0,
            0,3,1,3,1,3,
            0,2,0,0,3,0,1,0,3,0,1,2,
            2,0,3,2,0,0,2,0,0,2,0,1,0,1,0,2,0,1,
            1,0,2,0,0,1,2,3,0,0,2,1,0,1,0,3,1,0,2,0,3,0,2,0,
            3,0,1,0,0,1,2,0,0,2,0,2,1,0,0,1,0,3,1,0,0,0,1,0,2,0,2,0,1,0,
            0,0,0,2,1,0,2,0,1,2,3,0,2,1,0,2,1,3,0,3,1,0,3,1,2,1,3,0,0,3,2,3,0,0,3,1,
        ];

        let document = make_svg_document(tile_types, board_size);
        let filename="maze.svg";
        save_svg_file(document, filename);
    }

    {
        let board_size: u32 = 2; // Size 0 is a single hexagon, size N+1 is size N plus a ring of hexagons

        let tile_types = vec![
            1,
            0,0,3,0,0,0,
            2,1,3,1,0,1,3,1,2,1,3,1,
        ];

        let document = make_svg_document(tile_types, board_size);
        let filename="example_maze.svg";
        save_svg_file(document, filename);
    }

    {
        let board_size: u32 = 2; // Size 0 is a single hexagon, size N+1 is size N plus a ring of hexagons

        let tile_types = vec![
            1,
            0,0,3,0,0,0,
            2,1,3,1,0,1,3,1,2,1,3,1,
        ];

        let mut document = make_svg_document(tile_types, board_size);
        let image_width =
            HEXAGON_RADIUS * (5.0 + 3.0 * board_size as f64) + STROKE_WIDTH * 2.0 / ROOT_3;
        let image_height = HEXAGON_HEIGHT * (3.0 + 2.0 * board_size as f64);
        let centre = Coordinates {
            x: image_width / 2.0,
            y: image_height / 2.0,
        };

        for [solution_stroke_width, colour] in [["4","white"],["3","black"]].into_iter() {
            document=document
                .add(
                    SVGPath::new()
                        .set("d",format!(
                            "M{},{} l{},{} a{} {} 0 0 0 {} {} a{} {} 0 0 0 {} {} a{} {} 0 0 1 {} {} a{} {} 0 0 0 {} {} l{},{}",
                            centre.x,
                            centre.y-2.0*HEXAGON_HEIGHT,
                            -3.0*HEXAGON_RADIUS*0.75,
                            0.75*HEXAGON_HEIGHT,
                            1.5*HEXAGON_RADIUS,
                            1.5*HEXAGON_RADIUS,
                            -0.75*HEXAGON_RADIUS,
                            0.75*HEXAGON_HEIGHT,
                            1.5*HEXAGON_RADIUS,
                            1.5*HEXAGON_RADIUS,
                            0.75*HEXAGON_RADIUS,
                            0.75*HEXAGON_HEIGHT,
                            1.5*HEXAGON_RADIUS,
                            1.5*HEXAGON_RADIUS,
                            0.75*HEXAGON_RADIUS,
                            0.75*HEXAGON_HEIGHT,
                            1.5*HEXAGON_RADIUS,
                            1.5*HEXAGON_RADIUS,
                            0.75*HEXAGON_RADIUS,
                            0.75*HEXAGON_HEIGHT,
                            HEXAGON_RADIUS*0.75,
                            0.25*HEXAGON_HEIGHT,
                        ))
                        .set("stroke",colour)
                        .set("stroke-width", solution_stroke_width)
                        .set("stroke-linecap", "round")
                        .set("fill","none")
                );
        }

        let filename="example_solution.svg";
        save_svg_file(document, filename);
    }
}

fn save_svg_file(document: Document, filename: &str) {
    let svg_save_file_path = format!("output/{}", filename);
    let svg_save_result = svg::save(&svg_save_file_path, &document);

    match svg_save_result {
        Ok(_) => (),
        Err(error) => panic!(
            "Problem saving SVG file to {}:\n{:?}",
            svg_save_file_path, error
        ),
    };
}

fn make_svg_document(tile_types: Vec<u8>, board_size:u32) -> Document {
    let image_width =
        HEXAGON_RADIUS * (5.0 + 3.0 * board_size as f64) + STROKE_WIDTH * 2.0 / ROOT_3;
    let image_height = HEXAGON_HEIGHT * (3.0 + 2.0 * board_size as f64);
    let centre = Coordinates {
        x: image_width / 2.0,
        y: image_height / 2.0,
    };

    let hexagon_straight_line_endpoints: Vec<(f64, f64)> = (0..=5)
        .map(|n| {
            (
                centre.x
                    + HEXAGON_RADIUS * (n as f64 * HEXAGON_ANGLE).cos()
                    + HEXAGON_ROUNDED_CORNER_RADIUS
                        * HEXAGON_ANGLE.cos()
                        * ((n as f64 + 4.0) * HEXAGON_ANGLE).cos(),
                centre.y
                    + HEXAGON_RADIUS * (n as f64 * HEXAGON_ANGLE).sin()
                    + HEXAGON_ROUNDED_CORNER_RADIUS
                        * HEXAGON_ANGLE.cos()
                        * ((n as f64 + 4.0) * HEXAGON_ANGLE).sin(),
            )
        })
        .collect();

    let hexagon_rounded_corner_endpoints: Vec<(f64, f64)> = (0..=5)
        .map(|n| {
            (
                centre.x
                    + HEXAGON_RADIUS * (n as f64 * HEXAGON_ANGLE).cos()
                    + HEXAGON_ROUNDED_CORNER_RADIUS
                        * HEXAGON_ANGLE.cos()
                        * ((n as f64 + 2.0) * HEXAGON_ANGLE).cos(),
                centre.y
                    + HEXAGON_RADIUS * (n as f64 * HEXAGON_ANGLE).sin()
                    + HEXAGON_ROUNDED_CORNER_RADIUS
                        * HEXAGON_ANGLE.cos()
                        * ((n as f64 + 2.0) * HEXAGON_ANGLE).sin(),
            )
        })
        .collect();

    let hexagon_data = Data::new()
        .move_to(hexagon_straight_line_endpoints[0])
        .elliptical_arc_to((
            HEXAGON_ROUNDED_CORNER_RADIUS,
            HEXAGON_ROUNDED_CORNER_RADIUS,
            0,
            0,
            1,
            hexagon_rounded_corner_endpoints[0].0,
            hexagon_rounded_corner_endpoints[0].1,
        ))
        .line_to(hexagon_straight_line_endpoints[1])
        .elliptical_arc_to((
            HEXAGON_ROUNDED_CORNER_RADIUS,
            HEXAGON_ROUNDED_CORNER_RADIUS,
            0,
            0,
            1,
            hexagon_rounded_corner_endpoints[1].0,
            hexagon_rounded_corner_endpoints[1].1,
        ))
        .line_to(hexagon_straight_line_endpoints[2])
        .elliptical_arc_to((
            HEXAGON_ROUNDED_CORNER_RADIUS,
            HEXAGON_ROUNDED_CORNER_RADIUS,
            0,
            0,
            1,
            hexagon_rounded_corner_endpoints[2].0,
            hexagon_rounded_corner_endpoints[2].1,
        ))
        .line_to(hexagon_straight_line_endpoints[3])
        .elliptical_arc_to((
            HEXAGON_ROUNDED_CORNER_RADIUS,
            HEXAGON_ROUNDED_CORNER_RADIUS,
            0,
            0,
            1,
            hexagon_rounded_corner_endpoints[3].0,
            hexagon_rounded_corner_endpoints[3].1,
        ))
        .line_to(hexagon_straight_line_endpoints[4])
        .elliptical_arc_to((
            HEXAGON_ROUNDED_CORNER_RADIUS,
            HEXAGON_ROUNDED_CORNER_RADIUS,
            0,
            0,
            1,
            hexagon_rounded_corner_endpoints[4].0,
            hexagon_rounded_corner_endpoints[4].1,
        ))
        .line_to(hexagon_straight_line_endpoints[5])
        .elliptical_arc_to((
            HEXAGON_ROUNDED_CORNER_RADIUS,
            HEXAGON_ROUNDED_CORNER_RADIUS,
            0,
            0,
            1,
            hexagon_rounded_corner_endpoints[5].0,
            hexagon_rounded_corner_endpoints[5].1,
        ))
        .close();

    let hexagon_definition = SVGPath::new()
        .set("stroke", "none")
        .set("d", hexagon_data)
        .set("id", "hexagon");

    let tile_1_definition = Group::new()
        .add(Use::new().set("href", "#hexagon"))
        // .set("fill", "url(#pattern_1)")
        .set("id", "tile_1");

    let tile_2_definition = Group::new()
        .add(Use::new().set("href", "#hexagon"))
        // .set("fill", "url(#pattern_2)")
        .set("id", "tile_2");

    let tile_3_definition = Group::new()
        .add(Use::new().set("href", "#hexagon"))
        // .set("fill", "url(#pattern_3)")
        .set("id", "tile_3");

    let blur_filter_definition = Filter::new()
        .set("id", "blur")
        .set("filterUnits", "userSpaceOnUse")
        .add(FilterEffectGaussianBlur::new().set("stdDeviation",0.3));

    let displacement_filter_1_definition = Filter::new()
        .set("id","displacement_1")
        .set("filterUnits","UserSpaceOnUse")
        .add(FilterEffectTurbulence::new().set("type","turbulence").set("baseFrequency",0.2).set("numOctaves",2).set("result","turbulence"))
        .add(FilterEffectDisplacementMap::new().set("in","SourceGraphic").set("in2","turbulence").set("scale",9).set("xChannelSelector","R").set("yChannelSelector","G"));

    let displacement_filter_2_definition = Filter::new()
        .set("id","displacement_2")
        .set("filterUnits","UserSpaceOnUse")
        .add(FilterEffectTurbulence::new().set("type","turbulence").set("baseFrequency",0.1).set("numOctaves",2).set("result","turbulence"))
        .add(FilterEffectDisplacementMap::new().set("in","SourceGraphic").set("in2","turbulence").set("scale",3).set("xChannelSelector","R").set("yChannelSelector","G"));

    let displacement_filter_3_definition = Filter::new()
        .set("id","displacement_3")
        .set("filterUnits","UserSpaceOnUse")
        .add(FilterEffectGaussianBlur::new().set("stdDeviation",0.2).set("result","blur"))
        .add(FilterEffectTurbulence::new().set("type","fractalNoise").set("baseFrequency",1).set("numOctaves",1).set("result","turbulence"))
        .add(FilterEffectDisplacementMap::new().set("in","blur").set("in2","turbulence").set("scale",17).set("xChannelSelector","R").set("yChannelSelector","G"));

    let pattern_1a_definition = Pattern::new()
        .set("x", 0)
        .set("y", 0)
        .set("width", 3.3)
        .set("height", 3.3)
        .set("patternUnits", "userSpaceOnUse")
        .set("id", "pattern_1a")
        .add(Circle::new().set("cx",1.5).set("cy",1.5).set("r",1.2).set("fill", "#e42"))
        .set("patternTransform", "scale(0.9755)");

    let pattern_1b_definition = Pattern::new()
        .set("x", 0)
        .set("y", 0)
        .set("width", 3.3)
        .set("height", 3.3)
        .set("patternUnits", "userSpaceOnUse")
        .set("id", "pattern_1b")
        .add(Circle::new().set("cx",1.5).set("cy",1.5).set("r",1.2).set("fill", "#88a"))
        .set("patternTransform", "scale(0.9755) rotate(54.33766)");

    let pattern_1c_definition = Pattern::new()
        .set("x", 0)
        .set("y", 0)
        .set("width", 3.3)
        .set("height", 3.3)
        .set("patternUnits", "userSpaceOnUse")
        .set("id", "pattern_1c")
        .add(Circle::new().set("cx",1.5).set("cy",1.5).set("r",1.2).set("fill", "#937"))
        .set("patternTransform", "scale(0.9755) rotate(12.34667)");

    let pattern_1d_definition = Pattern::new()
        .set("x", 0)
        .set("y", 0)
        .set("width", image_width)
        .set("height", image_height)
        .set("patternUnits", "userSpaceOnUse")
        .set("id", "pattern_1d")
        .add(Rectangle::new().set("width",image_width).set("height",image_height).set("fill", "url(#pattern_1a)"))
        .add(Rectangle::new().set("width",image_width).set("height",image_height).set("fill", "url(#pattern_1b)"))
        .add(Rectangle::new().set("width",image_width).set("height",image_height).set("fill", "url(#pattern_1c)"));

    let pattern_1_definition = Pattern::new()
        .set("x", 0)
        .set("y", 0)
        .set("width", image_width)
        .set("height", image_height)
        .set("patternUnits", "userSpaceOnUse")
        .set("id", "pattern_1")
        .add(Rectangle::new().set("width",image_width).set("height",image_height).set("fill", "url(#pattern_1d)").set("filter", "url(#displacement_1)"));

    let pattern_2a_definition = Pattern::new()
        .set("width", 9)
        .set("height", 9)
        .set("patternUnits", "userSpaceOnUse")
        .set("id", "pattern_2a")
        .add(Rectangle::new().set("width", 9).set("height",9).set("fill","#c97"))
        .add(Rectangle::new().set("width",3).set("height",9).set("fill","#953"))
        .set("patternTransform", "scale(0.25) rotate(-62.34667)");

    let pattern_2_definition = Pattern::new()
        .set("width", image_width)
        .set("height", image_height)
        .set("patternUnits", "userSpaceOnUse")
        .set("id", "pattern_2")
        .add(Rectangle::new().set("width", image_width).set("height",image_height).set("fill","url(#pattern_2a)").set("filter", "url(#displacement_2)"));

    let pattern_3a_definition = Pattern::new()
        .set("width", 4)
        .set("height", 4)
        .set("patternUnits", "userSpaceOnUse")
        .set("id", "pattern_3a")
        .add(Rectangle::new().set("width", 4).set("height",4).set("fill","#b97"))
        .add(Circle::new().set("cx",1).set("cy",1).set("r",1).set("fill", "#963"))
        .add(Circle::new().set("cx",3).set("cy",1).set("r",1).set("fill", "#ed2"))
        .add(Circle::new().set("cx",1).set("cy",3).set("r",1).set("fill", "#ede"))
        .add(Circle::new().set("cx",3).set("cy",3).set("r",1).set("fill", "#fd5"))
        .set("patternTransform", "scale(0.5) rotate(-62.34667)");


    let pattern_3_definition = Pattern::new()
        .set("width", image_width)
        .set("height", image_height)
        .set("patternUnits", "userSpaceOnUse")
        .set("id", "pattern_3")
        .add(Rectangle::new().set("width", image_width).set("height",image_height).set("fill","url(#pattern_3a)").set("filter", "url(#displacement_3)"));

    let definitions = Definitions::new()
        .add(hexagon_definition)
        .add(tile_1_definition)
        .add(tile_2_definition)
        .add(tile_3_definition)
        .add(blur_filter_definition)
        .add(displacement_filter_1_definition)
        .add(displacement_filter_2_definition)
        .add(displacement_filter_3_definition)
        .add(pattern_1a_definition)
        .add(pattern_1b_definition)
        .add(pattern_1c_definition)
        .add(pattern_1d_definition)
        .add(pattern_1_definition)
        .add(pattern_2a_definition)
        .add(pattern_2_definition)
        .add(pattern_3a_definition)
        .add(pattern_3_definition);

    let mut document = Document::new()
        .set("viewBox", (0, 0, image_width, image_height))
        .add(definitions);

    for tile_type in 1..=3 {
        let mut mask = Mask::new()
            .set("x", 0)
            .set("y",0)
            .set("width", image_width)
            .set("height", image_height)
            .set("id",format!("mask_{}", tile_type));

        let mut index = 0;

        let spoke_angle = BOARD_CELL_LOCATION_ROTATION;
        let ring_radius = 0_f64;
        let tile_choice = tile_types[index];

        if tile_choice == tile_type {
            mask = mask.add(
                Use::new()
                    .set("href", "#hexagon")
                    .set(
                        "x",
                        ring_radius * spoke_angle.cos(),
                    )
                    .set(
                        "y",
                        ring_radius * spoke_angle.sin(),
                    )
                    .set("fill", "white"),
            );
        }

        index+=1;

        for ring in 0..=board_size {
            for spoke in 0..=5 {
                for offset in 0..ring {
                    let spoke_angle = spoke as f64 * HEXAGON_ANGLE + BOARD_CELL_LOCATION_ROTATION;
                    let ring_radius = ring as f64 * HEXAGON_HEIGHT;
                    let offset_angle = spoke_angle + 2.0 * HEXAGON_ANGLE;
                    let offset_distance = offset as f64 * HEXAGON_HEIGHT;
                    let tile_choice = tile_types[index];

                    if tile_choice == tile_type {
                        mask = mask.add(
                            Use::new()
                                .set("href", "#hexagon")
                                .set(
                                    "x",
                                    ring_radius * spoke_angle.cos()
                                        + offset_distance * offset_angle.cos(),
                                )
                                .set(
                                    "y",
                                    ring_radius * spoke_angle.sin()
                                        + offset_distance * offset_angle.sin(),
                                )
                                .set("fill", "white"),
                        );
                    }

                    index+=1;
                }
            }
        }

        document=document.add(mask);
    }

    document = document
        .add(Rectangle::new().set("width",image_width).set("height",image_height).set("fill","url(#pattern_1)").set("mask","url(#mask_1)"))
        .add(Rectangle::new().set("width",image_width).set("height",image_height).set("fill","url(#pattern_2)").set("mask","url(#mask_2)"))
        .add(Rectangle::new().set("width",image_width).set("height",image_height).set("fill","url(#pattern_3)").set("mask","url(#mask_3)"))
        .set("viewBox", (0, 0, image_width, image_height))
        .set("width", image_width*10.0)
        .set("height",image_height*10.0);

    document
}

struct Coordinates {
    x: f64,
    y: f64,
}
