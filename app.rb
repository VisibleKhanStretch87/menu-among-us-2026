# frozen_string_literal: true

module Menu
  BUILD = 'gzbr-b4a61b'
  SCORES = { "core" => 7, "utils" => 2, "misc" => 6 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 6 }.keys.sort
  end
end

puts Menu::BUILD if $PROGRAM_NAME == __FILE__
# w3zy-b9a7
